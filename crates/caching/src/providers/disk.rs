use std::{
    hash::Hash,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use crate::providers::{CacheProvider, Error};

pub type DeriveCachePathFn = fn(name: &str) -> PathBuf;

#[derive(Debug, Clone)]
pub struct DiskCache<T> {
    timeout: Option<Duration>,
    cache_path: Arc<Path>,
    _phantom: std::marker::PhantomData<T>,
}

unsafe impl<T> Send for DiskCache<T> {}
unsafe impl<T> Sync for DiskCache<T> {}

impl<T> DiskCache<T> {
    /// Creates a new DiskCache with the specified timeout and a persistent cache path.
    ///
    /// * `timeout` - The time duration after which cached entries expire. If `None`, entries do not expire.
    /// * `name` - The name of the cache directory. This will be appended to the chosen base cache directory.
    ///
    /// Returns `None` if the system's cache directory cannot be determined.
    /// See [dirs::cache_dir] for more info.
    pub fn new(timeout: Option<Duration>, name: impl AsRef<Path>) -> Option<Self> {
        Some(DiskCache {
            timeout,
            cache_path: dirs::cache_dir()?.join(name).into(),
            _phantom: std::marker::PhantomData,
        })
    }

    /// Creates a new DiskCache with a temporary cache path.
    ///
    /// * `timeout` - The time duration after which cached entries expire. If `None`, entries do not expire.
    /// * `name` - The name of the cache directory. This will be appended to the chosen base cache directory.
    pub fn new_temp(timeout: Option<Duration>, name: impl AsRef<Path>) -> Self {
        DiskCache {
            timeout,
            cache_path: std::env::temp_dir().join(name).into(),
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn get_cache_path(&self) -> &Path {
        &self.cache_path
    }
    pub fn set_cache_path(&mut self, path: impl AsRef<Path>) {
        self.cache_path = path.as_ref().into();
    }
    pub fn get_timeout(&self) -> Option<Duration> {
        self.timeout
    }
    pub fn set_timeout(&mut self, timeout: Option<Duration>) {
        self.timeout = timeout;
    }
}

impl<T, K: Hash> CacheProvider<T, K> for DiskCache<T>
where
    T: for<'de> serde::Deserialize<'de> + serde::Serialize,
{
    type DerivedKey = PathBuf;

    fn derive_key(&self, key: K) -> PathBuf {
        fn write_hex(bytes: &[u8]) -> String {
            bytes.iter().map(|b| format!("{:02x}", b)).collect()
        }

        let hash_string: String = {
            use std::hash::{DefaultHasher, Hasher};
            let mut hasher = DefaultHasher::new();
            key.hash(&mut hasher);
            let hash = hasher.finish();

            let bytes = u64::to_be_bytes(hash);
            write_hex(&bytes)
        };

        let prefix = {
            let mut ab = hash_string.chars().take(2);
            let (ac, bc) = unsafe { (ab.next().unwrap_unchecked(), ab.next().unwrap_unchecked()) };

            let a = ac.to_string();

            let b = bc.to_string();

            PathBuf::from(a.as_str()).join(b.as_str())
        };

        self.cache_path.join(prefix).join(hash_string)
    }

    fn write_bytes(&self, key: PathBuf, bytes: &[u8]) -> super::Result<()> {
        let parent = key.parent().ok_or(Error::MissingParent)?;
        if !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = std::fs::File::create(key)?;
        file.write_all(bytes)?;
        Ok(())
    }

    fn read_bytes(&self, key: PathBuf) -> super::Result<Vec<u8>> {
        let mut file = std::fs::File::open(key)?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;
        Ok(buf)
    }

    fn clear_key(&self, key: PathBuf) -> super::Result<()> {
        std::fs::remove_file(key)?;
        Ok(())
    }

    fn get_timeout(&self) -> Option<Duration> {
        self.timeout
    }

    fn has_derived_key(&self, key: PathBuf) -> super::Result<bool> {
        Ok(key.try_exists()?)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::providers::CacheProvider;

    #[test]
    fn test_cache_path_derivation() {
        let dc = super::DiskCache::<()>::new_temp(None, "test_cache");
        let cache_path = dc.derive_key("test_key");
        assert!(cache_path.is_relative());
        assert_eq!(cache_path.components().count(), 3);

        assert_eq!(cache_path, PathBuf::from("f/e/febb6d3f6382169b"));
    }
}
