use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

const CONFIG_MAGIC: &[u8; 16] = b"CUMSTER_CLI_CFG1";
const CONFIG_SIZE: usize = 1024;

#[used]
#[unsafe(no_mangle)]
pub static CONFIG_BLOCK: [u8; CONFIG_SIZE + 16] = {
    let mut block = [0u8; CONFIG_SIZE + 16];
    let mut i = 0;
    while i < 16 {
        block[i] = CONFIG_MAGIC[i];
        i += 1;
    }
    block
};

#[derive(Debug, Serialize, Deserialize)]
pub struct TemplateConfig {
    pub server_ip: String,
    pub server_port: String,
    pub server_name: String,
    pub sleep_interval: String,
    pub jitter_pct: String,
}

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
        let magic = b"CUMSTER_CLI_CFG1";
        if &CONFIG_BLOCK[..16] == magic {
            let data = &CONFIG_BLOCK[16..];
            let len = data.iter().position(|&c| c == 0).unwrap_or(data.len());
            if len > 0 {
                if let Ok(json_str) = std::str::from_utf8(&data[..len]) {
                    if let Ok(tc) = serde_json::from_str::<TemplateConfig>(json_str) {
                        let ip = tc.server_ip;
                        let port = tc.server_port;
                        // Handle IPv6 brackets
                        let server_addr_str = if ip.contains(':') && !ip.starts_with('[') {
                            format!("[{}]:{}", ip, port)
                        } else {
                            format!("{}:{}", ip, port)
                        };
                        
                        return Ok(Self {
                            bind_addr: "0.0.0.0:0".parse().unwrap(),
                            server_addr: server_addr_str.parse().context("Invalid server_addr")?,
                            server_name: tc.server_name,
                            sleep_interval: tc.sleep_interval.parse().context("Invalid sleep_interval")?,
                            jitter_percentage: tc.jitter_pct.parse().context("Invalid jitter_pct")?,
                        });
                    }
                }
            }
        }
        
        // Fallback for local debugging (cargo run)
        Ok(Self {
            bind_addr: "0.0.0.0:0".parse().unwrap(),
            server_addr: "127.0.0.1:4433".parse()?,
            server_name: "localhost".to_string(),
            sleep_interval: 5,
            jitter_percentage: 20,
        })
    }
}
