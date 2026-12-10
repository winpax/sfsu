use std::{
    collections::HashMap,
    hash::Hash,
    sync::{Arc, Mutex},
    time::Duration,
};

use crate::providers::CacheProvider;

pub struct MemoryCache<K, T> {
    timeout: Option<Duration>,
    cache: Arc<Mutex<HashMap<K, Vec<u8>>>>,
    _phantom: std::marker::PhantomData<T>,
}

impl<K, T> MemoryCache<K, T> {
    /// Creates a new MemoryCache with the specified timeout.
    pub fn new(timeout: Option<Duration>) -> Self {
        MemoryCache {
            timeout,
            cache: Default::default(),
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<K: Hash + Eq, T: for<'de> serde::Deserialize<'de> + serde::Serialize> CacheProvider<T, K>
    for MemoryCache<K, T>
{
    type DerivedKey = K;

    #[inline(always)]
    fn derive_key(&self, key: K) -> Self::DerivedKey {
        key
    }

    fn write_bytes(&mut self, key: Self::DerivedKey, bytes: &[u8]) -> super::Result<()> {
        self.cache.lock()?.insert(key, bytes.to_vec());
        Ok(())
    }

    fn read_bytes(&self, key: Self::DerivedKey) -> super::Result<Vec<u8>> {
        self.cache
            .lock()?
            .get(&key)
            .cloned()
            .ok_or(crate::providers::Error::MissingKey)
    }

    fn clear_key(&mut self, key: Self::DerivedKey) -> super::Result<()> {
        self.cache.lock()?.remove(&key);
        Ok(())
    }

    fn get_timeout(&self) -> Option<Duration> {
        self.timeout
    }
}
