use caching::providers::{CacheProvider, disk::DiskCache};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dc = DiskCache::<String>::new(None, "caching-example").expect("cache path exists");

    dc.set(123, "TestValue".to_string())?;

    println!("key 123: {}", dc.get(123)?);

    dc.invalidate(123)?;

    println!("key 123: {}", dc.get(123)?);

    Ok(())
}
