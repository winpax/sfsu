use std::{
    collections::HashMap,
    hash::Hash,
    sync::{Arc, Mutex},
    time::Duration,
};

use crate::providers::CacheProvider;

#[derive(Debug, Clone)]
pub struct MemoryCache<K, T> {
    timeout: Option<Duration>,
    cache: Arc<Mutex<HashMap<K, Vec<u8>>>>,
    _phantom: std::marker::PhantomData<T>,
}

unsafe impl<K, T> Send for MemoryCache<K, T> {}
unsafe impl<K, T> Sync for MemoryCache<K, T> {}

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

impl<K: Clone + Hash + Eq, T: for<'de> serde::Deserialize<'de> + serde::Serialize>
    CacheProvider<T, K> for MemoryCache<K, T>
{
    type DerivedKey = K;

    #[inline(always)]
    fn derive_key(&self, key: K) -> Self::DerivedKey {
        key
    }

    fn write_bytes(&self, key: Self::DerivedKey, bytes: &[u8]) -> super::Result<()> {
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

    fn clear_key(&self, key: Self::DerivedKey) -> super::Result<()> {
        self.cache.lock()?.remove(&key);
        Ok(())
    }

    fn get_timeout(&self) -> Option<Duration> {
        self.timeout
    }

    fn has_derived_key(&self, key: Self::DerivedKey) -> super::Result<bool> {
        Ok(self.cache.lock()?.contains_key(&key))
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use serde::{Deserialize, Serialize};

    use crate::providers::{CacheProvider, Error, memory::MemoryCache};

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
    enum Role {
        Developer,
        Artist,
        Other(String),
    }

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
    struct Person {
        name: String,
        age: u32,
        role: Role,
    }

    #[test]
    fn test_memory_cache() {
        let jane = Person {
            name: "Jane Doe".to_string(),
            age: 32,
            role: Role::Developer,
        };
        let john = Person {
            name: "John Doe".to_string(),
            age: 42,
            role: Role::Other("Personality Hire".to_string()),
        };

        let mc = MemoryCache::<u32, Person>::new(None);

        mc.set(1, jane.clone()).unwrap();
        mc.set(2, john.clone()).unwrap();

        let jane_1 = mc.get(1).unwrap();
        assert_eq!(jane, jane_1);

        let john_1 = mc.get(2).unwrap();
        assert_eq!(john, john_1);

        mc.invalidate(2).unwrap();

        let john_2 = mc.get(2).unwrap_err();

        assert_matches!(john_2, Error::MissingKey);
    }
}
