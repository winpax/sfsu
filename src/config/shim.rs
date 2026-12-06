//! Scoop shim handler

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::config::branch::{BranchConfigMockable, ScoopBranch};

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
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

impl Serialize for ScoopShim {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut shim_name: Cow<'_, str> = Cow::from(match self {
            ScoopShim::Kiennq => "kiennq",
            ScoopShim::Scoopcs => "scoopcs",
            ScoopShim::SeventyOne => "71",
        });

        let branch = BranchConfigMockable::load_branch().unwrap_or_default();

        if branch == ScoopBranch::Develop {
            shim_name.to_mut().insert_str(0, "scoop-shim-");
        }

        serializer.serialize_str(shim_name.as_ref())
    }
}

impl<'de> Deserialize<'de> for ScoopShim {
    fn deserialize<D>(deserializer: D) -> Result<ScoopShim, D::Error>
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
}

#[cfg(test)]
mod tests {
    use parking_lot::Mutex;

    static BRANCH_MUTEX: Mutex<()> = Mutex::new(());

    #[test]
    fn test_serialise_with_master() {
        use super::*;
        use serde_json;

        let _lock = BRANCH_MUTEX.lock();

        let mut mock = BranchConfigMockable::default();
        let ctx = BranchConfigMockable::load_branch_context();
        ctx.expect().returning(|| Ok(ScoopBranch::Master)).times(3);

        let shim = ScoopShim::Kiennq;
        let serialized = serde_json::to_string(&shim).unwrap();
        assert_eq!(serialized, "\"kiennq\"");

        let shim = ScoopShim::Scoopcs;
        let serialized = serde_json::to_string(&shim).unwrap();
        assert_eq!(serialized, "\"scoopcs\"");

        let shim = ScoopShim::SeventyOne;
        let serialized = serde_json::to_string(&shim).unwrap();
        assert_eq!(serialized, "\"71\"");

        mock.checkpoint();
    }

    #[test]
    fn test_serialise_with_develop() {
        use super::*;
        use serde_json;

        let _lock = BRANCH_MUTEX.lock();

        let mut mock = BranchConfigMockable::default();
        let ctx = BranchConfigMockable::load_branch_context();
        ctx.expect().returning(|| Ok(ScoopBranch::Develop)).times(3);

        let shim = ScoopShim::Kiennq;
        let serialized = serde_json::to_string(&shim).unwrap();
        assert_eq!(serialized, "\"scoop-shim-kiennq\"");

        let shim = ScoopShim::Scoopcs;
        let serialized = serde_json::to_string(&shim).unwrap();
        assert_eq!(serialized, "\"scoop-shim-scoopcs\"");

        let shim = ScoopShim::SeventyOne;
        let serialized = serde_json::to_string(&shim).unwrap();
        assert_eq!(serialized, "\"scoop-shim-71\"");

        mock.checkpoint();
    }
}
