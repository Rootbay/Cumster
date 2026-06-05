use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

const CONFIG_MAGIC: &[u8; 16] = b"CUMSTER_CLI_CFG1";
const CONFIG_SIZE: usize = 2048;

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConditionType {
    Hostname,
    Username,
    Domain,
    ProcessName,
    FilePath,
    Country,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConditionAction {
    Whitelist,
    Blacklist,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Condition {
    pub ctype: ConditionType,
    pub action: ConditionAction,
    pub value: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TemplateConfig {
    pub server_ip: String,
    pub server_port: String,
    pub server_name: String,
    pub sleep_interval: String,
    pub jitter_pct: String,
    pub kill_date: Option<u64>,
    pub fallback_ip: Option<String>,
    pub fallback_port: Option<String>,
    pub delay_execution: Option<u64>,
    pub msgbox_title: Option<String>,
    pub msgbox_message: Option<String>,
    pub msgbox_icon: Option<String>,
    pub conditions: Option<Vec<Condition>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub bind_addr: SocketAddr,
    pub server_addr: SocketAddr,
    pub server_name: String,
    pub sleep_interval: u64,
    pub jitter_percentage: u32,
    pub kill_date: Option<u64>,
    pub fallback_addr: Option<SocketAddr>,
    pub delay_execution: Option<u64>,
    pub msgbox_title: Option<String>,
    pub msgbox_message: Option<String>,
    pub msgbox_icon: Option<String>,
    pub conditions: Option<Vec<Condition>>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let magic = b"CUMSTER_CLI_CFG1";
        
        let mut buffer = [0u8; CONFIG_SIZE + 16];
        unsafe {
            let src = CONFIG_BLOCK.as_ptr();
            for i in 0..(CONFIG_SIZE + 16) {
                buffer[i] = std::ptr::read_volatile(src.add(i));
            }
        }

        if &buffer[..16] == magic {
            let data = &buffer[16..];
            let len = data.iter().position(|&c| c == 0).unwrap_or(data.len());
            if len > 0
                && let Ok(json_str) = std::str::from_utf8(&data[..len])
                    && let Ok(tc) = serde_json::from_str::<TemplateConfig>(json_str) {
                        let ip = tc.server_ip;
                        let port = tc.server_port;
                        // Handle IPv6 brackets
                        let server_addr_str = if ip.contains(':') && !ip.starts_with('[') {
                            format!("[{}]:{}", ip, port)
                        } else {
                            format!("{}:{}", ip, port)
                        };
                        
                        let fallback_addr = if let Some(ref f_ip) = tc.fallback_ip
                            && let Some(ref f_port) = tc.fallback_port
                            && !f_ip.trim().is_empty()
                            && !f_port.trim().is_empty() {
                                let f_addr_str = if f_ip.contains(':') && !f_ip.starts_with('[') {
                                    format!("[{}]:{}", f_ip, f_port)
                                } else {
                                    format!("{}:{}", f_ip, f_port)
                                };
                                f_addr_str.parse::<SocketAddr>().ok()
                            } else {
                                None
                            };
                        
                        return Ok(Self {
                            bind_addr: "0.0.0.0:0".parse().unwrap(),
                            server_addr: server_addr_str.parse().context("Invalid server_addr")?,
                            server_name: tc.server_name,
                            sleep_interval: tc.sleep_interval.parse().context("Invalid sleep_interval")?,
                            jitter_percentage: tc.jitter_pct.parse().context("Invalid jitter_pct")?,
                            kill_date: tc.kill_date,
                            fallback_addr,
                            delay_execution: tc.delay_execution,
                            msgbox_title: tc.msgbox_title,
                            msgbox_message: tc.msgbox_message,
                            msgbox_icon: tc.msgbox_icon,
                            conditions: tc.conditions,
                        });
                    }
        }
        
        // Fallback for local debugging (cargo run)
        Ok(Self {
            bind_addr: "0.0.0.0:0".parse().unwrap(),
            server_addr: "127.0.0.1:4433".parse()?,
            server_name: "localhost".to_string(),
            sleep_interval: 2,
            jitter_percentage: 20,
            kill_date: None,
            fallback_addr: None,
            delay_execution: None,
            msgbox_title: None,
            msgbox_message: None,
            msgbox_icon: None,
            conditions: None,
        })
    }
}
