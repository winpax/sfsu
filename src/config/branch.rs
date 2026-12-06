//! Scoop branch configuration

use std::{convert::Infallible, fmt::Display, str::FromStr};

use serde::{Deserialize, Serialize};

use mockall_double::double;

mod config {
    use serde::{Deserialize, Serialize};
    use serde_with::skip_serializing_none;

    use crate::config::Scoop;

    #[skip_serializing_none]
    #[derive(Debug, Default, Clone, Serialize, Deserialize)]
    #[allow(clippy::struct_excessive_bools)]
    pub struct BranchConfig {
        #[serde(default, rename = "scoop_branch")]
        /// Allow to use different branch than master
        ///
        /// Could be used for testing specific functionalities before released into all users
        ///
        /// If you want to receive updates earlier to test new functionalities use develop (see: <https://github.com/ScoopInstaller/Scoop/issues/2939>)
        pub branch: super::ScoopBranch,
    }

    #[mockall::automock]
    impl BranchConfig {
        pub fn load() -> std::io::Result<Self> {
            let config_path = Scoop::get_path();

            let config = std::fs::read_to_string(config_path)?;

            let config: Self = serde_json::from_str(&config)?;

            Ok(config)
        }

        #[allow(dead_code)]
        pub fn load_branch() -> std::io::Result<super::ScoopBranch> {
            let config = Self::load()?;

            Ok(config.branch)
        }
    }
}

#[double]
pub use config::BranchConfig as BranchConfigMockable;

pub use config::BranchConfig;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
/// Which Scoop branch to use
pub enum ScoopBranch {
    #[default]
    /// The default branch
    Master,
    /// The develop branch
    Develop,
    /// A custom branch
    Other(String),
}

impl Serialize for ScoopBranch {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for ScoopBranch {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;

        match s.as_str() {
            "master" => Ok(Self::Master),
            "develop" => Ok(Self::Develop),
            _ => Ok(Self::Other(s)),
        }
    }
}

impl ScoopBranch {
    #[must_use]
    /// Get the branch name
    pub fn name(&self) -> &str {
        match self {
            ScoopBranch::Master => "master",
            ScoopBranch::Develop => "develop",
            Self::Other(branch) => branch.as_str(),
        }
    }
}

impl Display for ScoopBranch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl FromStr for ScoopBranch {
    type Err = Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(match value {
            "master" => Self::Master,
            "develop" => Self::Develop,
            _ => Self::Other(value.to_string()),
        })
    }
}

impl<T: AsRef<str>> From<T> for ScoopBranch {
    fn from(value: T) -> Self {
        // SAFETY: `unwrap_unchecked` here is safe because the `FromStr` implementation
        // will never return an error
        unsafe { value.as_ref().parse().unwrap_unchecked() }
    }
}
