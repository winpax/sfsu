use std::{
    hash::Hash,
    time::{Duration, SystemTime},
};

use crate::entry::CacheEntry;

#[cfg(feature = "disk")]
pub mod disk;
#[cfg(feature = "memory")]
pub mod memory;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parsing: {0}")]
    Serialization(#[from] postcard::Error),
    #[error("Cache posioned")]
    Posion,
    #[error("Cache does not contain the requested key")]
    MissingKey,
    #[error("Cache dir is missing a parent")]
    MissingParent,
}

impl<T> From<std::sync::PoisonError<T>> for Error {
    fn from(_: std::sync::PoisonError<T>) -> Self {
        Error::Posion
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

pub trait CacheProvider<T: for<'de> serde::Deserialize<'de> + serde::Serialize, K: Hash> {
    type DerivedKey: Clone;

    fn derive_key(&self, key: K) -> Self::DerivedKey;
    fn write_bytes(&self, key: Self::DerivedKey, bytes: &[u8]) -> Result<()>;
    fn read_bytes(&self, key: Self::DerivedKey) -> Result<Vec<u8>>;
    fn clear_key(&self, key: Self::DerivedKey) -> Result<()>;
    fn get_timeout(&self) -> Option<Duration>;

    fn has_derived_key(&self, key: Self::DerivedKey) -> Result<bool>;

    fn has_key(&self, key: K) -> Result<bool> {
        self.has_derived_key(self.derive_key(key))
    }

    fn check_timeout(&self, entry: &CacheEntry<T>) -> bool {
        if let Some(timeout) = self.get_timeout() {
            let now = SystemTime::now();
            let Ok(saved_duration) = now.duration_since(entry.saved) else {
                return false;
            };

            saved_duration < timeout
        } else {
            true
        }
    }

    fn get(&self, key: K) -> Result<T> {
        let key = self.derive_key(key);

        if !self.has_derived_key(key.clone())? {
            return Err(Error::MissingKey);
        }

        let bytes = self.read_bytes(key.clone())?;

        let entry: CacheEntry<T> = postcard::from_bytes(bytes.as_ref())?;

        if self.check_timeout(&entry) {
            Ok(entry.value)
        } else {
            self.clear_key(key)?;
            Err(Error::MissingKey)
        }
    }

    fn set(&self, key: K, value: T) -> Result<()> {
        let key = self.derive_key(key);

        let entry = CacheEntry {
            saved: SystemTime::now(),
            value,
        };
        let buf = postcard::to_allocvec(&entry)?;

        self.write_bytes(key, buf.as_ref())
    }

    fn invalidate(&self, key: K) -> Result<()> {
        let key = self.derive_key(key);
        self.clear_key(key)
    }
}
