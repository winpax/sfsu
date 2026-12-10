use std::time::SystemTime;

use serde::{Deserialize, Serialize};

pub struct CacheEntry<T> {
    pub(crate) saved: SystemTime,
    pub(crate) value: T,
}

impl<T> Serialize for CacheEntry<T>
where
    T: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        (&self.saved, &self.value).serialize(serializer)
    }
}

impl<'de, T> Deserialize<'de> for CacheEntry<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let (saved, value) = <(SystemTime, T)>::deserialize(deserializer)?;
        Ok(CacheEntry { saved, value })
    }
}
