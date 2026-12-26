use std::str::FromStr;

use clap::Args;

use crate::{
    buckets::{self, Bucket},
    contexts::ScoopContext,
    matching::{Matcher, args::matcher::QueryMatchers, pattern},
};

pub type Result<T, E = Error> = std::result::Result<T, E>;

pub mod matcher {
    use std::{collections::HashMap, ops::Deref, vec};

    use super::Result;

    use crate::{
        buckets::Bucket,
        contexts::ScoopContext,
        matching::Matcher,
        packages::{Manifest, SearchMode},
    };

    #[derive(Debug, Clone)]
    pub struct QueryMatcher {
        pub bucket: Option<Bucket>,
        pub matcher: Matcher,
    }

    impl QueryMatcher {
        pub fn list_manifests(
            &self,
            ctx: &impl ScoopContext,
            default_buckets: &[Bucket],
        ) -> HashMap<Bucket, Box<[Manifest]>> {
            let buckets = if let Some(ref bucket) = self.bucket {
                Box::new([bucket.clone()])
            } else {
                default_buckets.to_vec().into_boxed_slice()
            };

            buckets
                .into_iter()
                .filter_map(|bucket| {
                    match bucket.matches(ctx, true, &self.matcher, SearchMode::Name) {
                        Ok(manifests) => {
                            if manifests.is_empty() {
                                None
                            } else {
                                Some((bucket, manifests))
                            }
                        }
                        _ => None,
                    }
                })
                .collect()
        }
    }

    pub struct QueryMatchers(pub(super) Box<[QueryMatcher]>);

    impl Deref for QueryMatchers {
        type Target = [QueryMatcher];

        fn deref(&self) -> &Self::Target {
            self.0.deref()
        }
    }

    impl QueryMatchers {
        pub fn list_manifests(
            &self,
            ctx: &impl ScoopContext,
        ) -> Result<HashMap<Bucket, Box<[Manifest]>>> {
            let all_buckets = Bucket::list_all(ctx)?;

            Ok(self
                .iter()
                .map(|query| query.list_manifests(ctx, &all_buckets))
                .fold(HashMap::new(), |acc, map| {
                    acc.into_iter().chain(map).collect()
                }))
        }
    }

    impl FromIterator<QueryMatcher> for QueryMatchers {
        fn from_iter<I: IntoIterator<Item = QueryMatcher>>(iter: I) -> Self {
            Self(FromIterator::from_iter(iter))
        }
    }

    impl IntoIterator for QueryMatchers {
        type Item = QueryMatcher;

        type IntoIter = vec::IntoIter<QueryMatcher>;

        fn into_iter(self) -> Self::IntoIter {
            self.0.into_iter()
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Missing query")]
    MissingQuery,
    #[error("{0}")]
    Buckets(#[from] buckets::Error),
    #[error("{0}")]
    Pattern(#[from] pattern::Error),
}

#[derive(Debug, Args, Clone)]
pub struct ArgsMatcher {
    #[clap(help = "The package(s) query")]
    query: Vec<QueryPattern>,

    #[clap(
        short,
        long,
        help = "Whether or not the pattern should match case-sensitively"
    )]
    pub case_sensitive: bool,
}

impl ArgsMatcher {
    pub fn get_matchers(&self, ctx: &impl ScoopContext) -> Result<QueryMatchers> {
        self.query
            .iter()
            .map(|query| {
                let matcher = query.get_matcher()?.case_sensitive(self.case_sensitive);
                let bucket = query
                    .bucket
                    .as_ref()
                    .map(|bucket_name| Bucket::from_name(ctx, bucket_name))
                    .transpose()?;

                Ok(matcher::QueryMatcher { bucket, matcher })
            })
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct QueryPattern {
    pub bucket: Option<String>,
    pub query: String,
}

impl QueryPattern {
    pub fn get_matcher(&self) -> super::pattern::Result<Matcher> {
        self.query.parse()
    }

    pub fn get_buckets(&self, ctx: &impl ScoopContext) -> Result<Box<[Bucket]>> {
        if let Some(ref bucket) = self.bucket {
            let bucket = Bucket::from_name(ctx, bucket)?;

            Ok(Box::new([bucket]))
        } else {
            Ok(Bucket::list_all(ctx)?)
        }
    }
}

impl FromStr for QueryPattern {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() || s.chars().all(char::is_whitespace) {
            return Err(Error::MissingQuery);
        }

        Ok(if let Some((bucket, pattern)) = s.split_once('/') {
            Self {
                bucket: Some(bucket.to_string()),
                query: pattern.to_string(),
            }
        } else {
            Self {
                bucket: None,
                query: s.to_string(),
            }
        })
    }
}
