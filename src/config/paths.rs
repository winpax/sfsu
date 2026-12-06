use std::{
    ops::Deref,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::system::paths::Paths;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct GlobalPath(PathBuf);

impl AsRef<Path> for GlobalPath {
    fn as_ref(&self) -> &Path {
        self.0.as_path()
    }
}

impl Deref for GlobalPath {
    type Target = Path;

    fn deref(&self) -> &Self::Target {
        self.0.as_path()
    }
}

impl Default for GlobalPath {
    /// Gets the default scoop path
    fn default() -> Self {
        Self(
            Paths::CommonAppData
                .into_path()
                .unwrap_or_else(|| "C:\\ProgramData".into())
                .join("scoop"),
        )
    }
}

impl From<GlobalPath> for PathBuf {
    fn from(global_path: GlobalPath) -> Self {
        global_path.0
    }
}

impl From<PathBuf> for GlobalPath {
    fn from(path: PathBuf) -> Self {
        Self(path)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct RootPath(PathBuf);

impl AsRef<Path> for RootPath {
    fn as_ref(&self) -> &Path {
        self.0.as_path()
    }
}

impl Deref for RootPath {
    type Target = Path;

    fn deref(&self) -> &Self::Target {
        self.0.as_path()
    }
}

impl Default for RootPath {
    fn default() -> Self {
        let path = dirs::home_dir().expect("home dir");
        Self(path.join("scoop"))
    }
}

impl From<RootPath> for PathBuf {
    fn from(root_path: RootPath) -> Self {
        root_path.0
    }
}

impl From<PathBuf> for RootPath {
    fn from(path: PathBuf) -> Self {
        Self(path)
    }
}
