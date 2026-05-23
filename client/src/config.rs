use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub bind_addr: SocketAddr,
    pub server_addr: SocketAddr,
    pub server_name: String,
    pub sleep_interval: u64,
    pub jitter_percentage: u32,
}

impl Config {
    pub fn load() -> Result<Self> {
        Ok(Self {
            bind_addr: "0.0.0.0:0".parse().unwrap(),
            server_addr: env!("C2_SERVER_ADDR").parse()?,
            server_name: env!("C2_SERVER_NAME").to_string(),
            sleep_interval: env!("C2_SLEEP_INTERVAL").parse()?,
            jitter_percentage: env!("BEACON_JITTER_PCT").parse()?,
        })
    }
}
