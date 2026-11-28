//! The host supplies HTTPS transport. A missing resource is distinct from a transport failure.
use std::io::{self, Read};
use std::sync::OnceLock;

pub type ResourceProvider = fn(&str) -> io::Result<Option<Box<dyn Read>>>;
static PROVIDER: OnceLock<ResourceProvider> = OnceLock::new();

pub fn install_resource_provider(provider: ResourceProvider) -> io::Result<()> {
    PROVIDER.set(provider).map_err(|_| {
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "dataset transport already configured",
        )
    })
}

fn open(url: &str) -> io::Result<Option<Box<dyn Read>>> {
    if !url.starts_with("https://")
        && !url.starts_with("http://127.0.0.1/")
        && !url
            .strip_prefix("http://127.0.0.1:")
            .and_then(|s| s.split_once('/'))
            .is_some_and(|(port, _)| port.parse::<u16>().is_ok())
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected HTTPS or loopback HTTP",
        ));
    }
    PROVIDER.get().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotConnected, "dataset transport unavailable")
    })?(url)
}

pub fn open_resource(url: &str) -> io::Result<Box<dyn Read>> {
    open(url)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "dataset resource unavailable"))
}

pub fn read_resource(url: &str, limit: u64) -> io::Result<Option<Vec<u8>>> {
    let Some(stream) = open(url)? else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    stream
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "response exceeds expected size",
        ));
    }
    Ok(Some(bytes))
}
