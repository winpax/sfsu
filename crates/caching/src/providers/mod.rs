pub mod disk;
pub mod memory;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parsing: {0}")]
    Serialization(#[from] postcard::Error),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

pub trait CacheProvider<T: for<'de> serde::Deserialize<'de> + serde::Serialize, K> {
    fn derive_key(&self, key: &str) -> K;
    fn write_bytes(&mut self, key: K, bytes: &[u8]) -> Result<()>;
    fn read_bytes(&self, key: K) -> Result<Vec<u8>>;
    fn clear_key(&mut self, key: K) -> Result<()>;

    fn get(&self, key: &str) -> Result<T> {
        let key = self.derive_key(key);
        let bytes = self.read_bytes(key)?;

        let x = postcard::from_bytes(bytes.as_ref())?;

        Ok(x)
    }

    fn set(&mut self, key: &str, value: T) -> Result<()> {
        let key = self.derive_key(key);
        let mut buf = vec![];
        postcard::to_slice(&value, buf.as_mut())?;

        self.write_bytes(key, buf.as_ref())
    }

    fn invalidate(&mut self, key: &str) -> Result<()> {
        let key = self.derive_key(key);
        self.clear_key(key)
    }
}
