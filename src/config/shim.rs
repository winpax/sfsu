//! Scoop shim handler

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::config::{Scoop, branch::ScoopBranch};

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
/// Scoop shim builds
pub enum ScoopShim {
    #[default]
    /// Use the kiennq shim
    Kiennq,
    /// Use the scoopcs shim
    Scoopcs,
    /// Use the 71 shim
    SeventyOne,
}

pub fn deserialise_with<'de, D>(deserializer: D) -> Result<ScoopShim, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;

    match s.trim_start_matches("scoop-shim-").to_lowercase().as_str() {
        "kiennq" => Ok(ScoopShim::Kiennq),
        "scoopcs" => Ok(ScoopShim::Scoopcs),
        "71" => Ok(ScoopShim::SeventyOne),
        variant => Err(serde::de::Error::unknown_variant(
            variant,
            &["kiennq", "scoopcs", "71"],
        )),
    }
}

#[allow(clippy::trivially_copy_pass_by_ref)]
pub fn serialise_with<S>(shim: &ScoopShim, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let mut shim_name: Cow<'_, str> = Cow::from(match shim {
        ScoopShim::Kiennq => "kiennq",
        ScoopShim::Scoopcs => "scoopcs",
        ScoopShim::SeventyOne => "71",
    });

    let branch_cfg = Scoop::load_branch().unwrap_or_default();
    let branch = branch_cfg.branch;

    if branch == ScoopBranch::Develop {
        shim_name.to_mut().insert_str(0, "scoop-shim-");
    }

    serializer.serialize_str(shim_name.as_ref())
}

#[cfg(test)]
mod tests {
    // TODO: Tests
}
