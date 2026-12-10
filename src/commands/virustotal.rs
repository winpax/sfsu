use std::time::Duration;

use crate::{
    Architecture, config,
    contexts::ScoopContext,
    hash::Hash,
    packages::{CreateManifest, Manifest, metadata, reference::package},
    progress::{ProgressOptions, indicatif::ProgressBar, style},
    requests::USER_AGENT,
};
use anyhow::Context;
use caching::providers::{CacheProvider, disk::DiskCache};
use clap::{Parser, ValueEnum};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    calm_panic::CalmUnwrap,
    errors::{RecoverableError, RecoverableResult},
    limits::RateLimiter,
    output::colours::{eprintln_green, eprintln_red, eprintln_yellow},
};

impl RecoverableError for async_vt3::error::VtError {
    fn recoverable(&self) -> bool {
        matches!(
            self,
            async_vt3::error::VtError::TransientError
                | async_vt3::error::VtError::AlreadyExistsError
                | async_vt3::error::VtError::NotFoundError
                | async_vt3::error::VtError::NotAvailableYet
        )
    }
}

#[derive(Debug, Copy, Clone, ValueEnum, PartialEq, Eq, PartialOrd, Ord)]
enum Status {
    Undetected,
    Suspicious,
    Malicious,
}

impl Status {
    #[allow(clippy::cast_precision_loss, clippy::cast_sign_loss)]
    pub fn from_stats(dangerous: u64, total: u64) -> Self {
        let dangerous = dangerous as f64;
        let total = total as f64;
        let ratio = dangerous / total;

        if ratio > 0.1 {
            Self::Malicious
        } else if dangerous > 0.0 {
            Self::Suspicious
        } else {
            Self::Undetected
        }
    }
}

#[derive(Debug, Clone)]
enum SearchType {
    FileHash(Hash),
    Url(String),
}

#[derive(Debug, Clone)]
struct StrippedManifest {
    name: String,
    bucket: String,
    search_type: SearchType,
}

impl StrippedManifest {
    fn new(manifest: &Manifest, search_type: SearchType) -> Self {
        Self {
            name: unsafe { manifest.name() }.to_string(),
            bucket: unsafe { manifest.bucket() }.to_string(),
            search_type,
        }
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
struct VirustotalResult {
    detected: u64,
    total: u64,
}

impl VirustotalResult {
    /// Value should be a `Root` object
    fn extract_info(value: &serde_json::Value) -> anyhow::Result<Self> {
        let stats = &value["data"]["attributes"]["last_analysis_stats"];
        let detected = stats["malicious"].as_u64().context("no malicious")?
            + stats["suspicious"].as_u64().context("no suspicious")?;
        let total = detected + stats["undetected"].as_u64().context("no undetected")?;

        Ok(VirustotalResult { detected, total })
    }

    fn to_status(self) -> Status {
        Status::from_stats(self.detected, self.total)
    }
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Parser)]
/// Scan a file with `VirusTotal`
pub struct Args {
    #[clap(help = "The apps to scan for viruses")]
    apps: Vec<package::Reference>,

    #[clap(
        short,
        long,
        help = "Whether or not the pattern should match case-sensitively"
    )]
    case_sensitive: bool,

    #[clap(short, long, help = "The bucket to exclusively search in")]
    bucket: Option<String>,

    #[clap(
        long,
        help = "Only show apps with a higher status than the specified one"
    )]
    filter: Option<Status>,

    #[clap(from_global)]
    arch: Architecture,

    #[clap(short = 'A', long, help = "Scan all installed apps")]
    all: bool,

    #[clap(from_global)]
    json: bool,

    #[clap(short = 'C', long = "no_cache", help = "Avoid using cached results from virustotal", action = clap::ArgAction::SetFalse)]
    cache: bool,
}

impl super::Command for Args {
    const BETA: bool = true;

    async fn runner(
        self,
        ctx: &impl ScoopContext<Config = config::Scoop>,
    ) -> Result<(), anyhow::Error> {
        let config = ctx.config();
        let api_key = config.virustotal_api_key.clone().calm_expect(
            "No virustotal api key found.\n  Get one at https://www.virustotal.com/gui/my-apikey and set with\n  scoop config virustotal_api_key <API key>",
        );

        let client = async_vt3::VtClient::new(&api_key).user_agent(USER_AGENT);

        #[allow(clippy::redundant_closure)]
        let manifests = if self.all {
            ctx.installed_apps()?
                .into_par_iter()
                .map(|path| metadata::resolve_manifest_path(path.join("current")))
                .filter(|path| path.exists())
                // The closure is redundant, but it's necessary to avoid a rust-analyzer error
                .map(|path| Manifest::from_path(path))
                .collect::<Result<_, _>>()?
        } else {
            let manifests = self
                .apps
                .iter()
                .map(|reference| async move { reference.list_manifests(ctx).await });

            futures::future::try_join_all(manifests)
                .await?
                .into_par_iter()
                .flatten()
                .collect::<Vec<_>>()
        };

        let pb = ProgressBar::new(manifests.len() as u64)
            .with_style(style(Some(ProgressOptions::PosLen), None));

        let rate_limiter = RateLimiter::new(4, Duration::from_secs(5));

        let cache = (self.cache)
            .then(|| {
                DiskCache::<VirustotalResult>::new(None, "sfsu-virustotal-cache")
                    .context("Missing cache directory")
            })
            .transpose()?;

        let matches = manifests
            .into_iter()
            .filter_map(|manifest| {
                let result = match manifest.install_config(self.arch).hash {
                    Some(hash) => Some(hash.map(SearchType::FileHash).into_vec()),
                    _ => manifest
                        .install_config(self.arch)
                        .urls
                        .map(|url| url.map(SearchType::Url).into_vec()),
                };

                result.map(|result| {
                    result
                        .into_iter()
                        .map(|r| (StrippedManifest::new(&manifest, r.clone()), r))
                        .collect::<Vec<_>>()
                })
            })
            .flatten()
            .map(|(manifest, search_type)| {
                let client = client.clone();
                let pb = pb.clone();
                let rate_limiter = rate_limiter.clone();
                let cache = cache.clone();
                async move {
                    let key: &str = match search_type {
                        SearchType::FileHash(ref hash) => &hash.to_string(),
                        SearchType::Url(ref url) => url,
                    };
                    let cache_match = if let Some(ref cache) = cache {
                        cache.has_key(key)?
                    } else {
                        false
                    };

                    let status_info = if let Some(ref cache) = cache
                        && cache_match
                    {
                        cache.get(key)?
                    } else {
                        rate_limiter.wait().await;

                        let result = match search_type {
                            SearchType::FileHash(ref hash) => {
                                let result =
                                    client.file_info(&hash.to_string()).await.recoverable();

                                match result {
                                    Some(result) => serde_json::to_value(result?)?,
                                    _ => {
                                        return anyhow::Ok((manifest, None));
                                    }
                                }
                            }
                            SearchType::Url(ref url) => {
                                let result = client.url_info(url).await.recoverable();

                                match result {
                                    Some(result) => serde_json::to_value(result?)?,
                                    None => return anyhow::Ok((manifest, None)),
                                }
                            }
                        };

                        let result = VirustotalResult::extract_info(&result)?;

                        if let Some(ref cache) = cache {
                            cache.set(key, result)?;
                        }

                        result
                    };

                    pb.inc(1);

                    anyhow::Ok((manifest, Some((status_info.to_status(), status_info))))
                }
            });

        let matches: Vec<(StrippedManifest, Option<(Status, VirustotalResult)>)> =
            futures::future::try_join_all(matches).await?;

        self.handle_matches(matches)?;

        Ok(())
    }
}

impl Args {
    fn handle_matches(
        &self,
        matches: Vec<(StrippedManifest, Option<(Status, VirustotalResult)>)>,
    ) -> std::fmt::Result {
        for (manifest, result) in matches {
            if let Some((file_status, status_info)) = result {
                let this = &self;
                let detected = status_info.detected;
                let total = status_info.total;
                if let Some(filter) = this.filter
                    && file_status <= filter
                {
                    return Ok(());
                }
                let mut info = format!("{}/{}: {detected}/{total}", manifest.bucket, manifest.name);
                if let SearchType::FileHash(hash) = manifest.search_type {
                    use std::fmt::Write;

                    write!(
                        info,
                        ". See more at https://www.virustotal.com/gui/url/{hash}"
                    )?;
                }
                match file_status {
                    Status::Malicious => eprintln_red!("{info}"),
                    Status::Suspicious => eprintln_yellow!("{info}"),
                    Status::Undetected => eprintln_green!("{info}"),
                }
            } else {
                eprintln!(
                    "Missing virustotal info for {}. Try again later.",
                    manifest.name
                );
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_ord() {
        assert!(Status::Malicious > Status::Suspicious);
        assert!(Status::Suspicious > Status::Undetected);
    }
}
