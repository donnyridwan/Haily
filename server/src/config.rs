//! Runtime configuration from environment variables.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;

/// Server settings. Everything a business owner might change later lives in the
/// database (Settings screen); only deployment details live here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Directory holding `haily.db`, `photos/`, `files/` and `backups/`.
    pub data_dir: PathBuf,
    /// Address the HTTP server listens on.
    pub addr: SocketAddr,
}

pub const DEFAULT_PORT: u16 = 8080;

impl Config {
    /// Read `HAILY_DATA_DIR` (default `./data`), `HAILY_HOST` (default `0.0.0.0`)
    /// and `HAILY_PORT` (default `8080`).
    pub fn from_env() -> Result<Self, String> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Same as [`Config::from_env`] but with an injectable lookup, for tests.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let data_dir = get("HAILY_DATA_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("./data"));
        let host: IpAddr = match get("HAILY_HOST").filter(|v| !v.is_empty()) {
            Some(v) => v
                .parse()
                .map_err(|_| format!("HAILY_HOST is not an IP address: {v}"))?,
            None => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        };
        let port: u16 = match get("HAILY_PORT").filter(|v| !v.is_empty()) {
            Some(v) => v
                .parse()
                .map_err(|_| format!("HAILY_PORT is not a port number: {v}"))?,
            None => DEFAULT_PORT,
        };
        Ok(Self {
            data_dir,
            addr: SocketAddr::new(host, port),
        })
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("haily.db")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn defaults() {
        let c = Config::from_lookup(lookup(&[])).unwrap();
        assert_eq!(c.data_dir, PathBuf::from("./data"));
        assert_eq!(c.addr.port(), 8080);
        assert_eq!(c.db_path(), PathBuf::from("./data/haily.db"));
    }

    #[test]
    fn overrides() {
        let c = Config::from_lookup(lookup(&[
            ("HAILY_DATA_DIR", "/data"),
            ("HAILY_HOST", "127.0.0.1"),
            ("HAILY_PORT", "9000"),
        ]))
        .unwrap();
        assert_eq!(c.data_dir, PathBuf::from("/data"));
        assert_eq!(c.addr.to_string(), "127.0.0.1:9000");
    }

    #[test]
    fn rejects_bad_port() {
        assert!(Config::from_lookup(lookup(&[("HAILY_PORT", "abc")])).is_err());
    }
}
