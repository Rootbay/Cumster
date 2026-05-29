use crate::plugins::Plugin;
use anyhow::Result;
use async_trait::async_trait;
use shared::models::registry::{
    RegistryHive, RegistryRequest, RegistryResponse, RegistryValue, RegistryValueData,
};
use shared::protocol::command::ACTION_REGISTRY;

#[cfg(windows)]
use winreg::{
    RegKey, RegValue,
    enums::{
        HKEY_CLASSES_ROOT, HKEY_CURRENT_CONFIG, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, HKEY_USERS,
        KEY_READ, KEY_WRITE, REG_BINARY, REG_DWORD, REG_EXPAND_SZ, REG_MULTI_SZ, REG_NONE,
        REG_QWORD, REG_SZ,
    },
    types::FromRegValue,
};

pub struct RegistryPlugin;

impl Default for RegistryPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl RegistryPlugin {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    #[cfg(windows)]
    fn get_hive(&self, hive: &RegistryHive) -> RegKey {
        match hive {
            RegistryHive::ClassesRoot => RegKey::predef(HKEY_CLASSES_ROOT),
            RegistryHive::CurrentUser => RegKey::predef(HKEY_CURRENT_USER),
            RegistryHive::LocalMachine => RegKey::predef(HKEY_LOCAL_MACHINE),
            RegistryHive::Users => RegKey::predef(HKEY_USERS),
            RegistryHive::CurrentConfig => RegKey::predef(HKEY_CURRENT_CONFIG),
        }
    }

    #[cfg(windows)]
    fn decode_value(&self, val: &RegValue) -> RegistryValueData {
        match val.vtype {
            REG_SZ => {
                if let Ok(s) = String::from_reg_value(val) {
                    RegistryValueData::String(s)
                } else {
                    RegistryValueData::String(self.decode_string_lossy(&val.bytes))
                }
            }
            REG_EXPAND_SZ => {
                if let Ok(s) = String::from_reg_value(val) {
                    RegistryValueData::ExpandString(s)
                } else {
                    RegistryValueData::ExpandString(self.decode_string_lossy(&val.bytes))
                }
            }
            REG_MULTI_SZ => {
                if let Ok(strings) = <Vec<String>>::from_reg_value(val) {
                    RegistryValueData::MultiString(strings)
                } else {
                    RegistryValueData::MultiString(self.decode_multi_string_lossy(&val.bytes))
                }
            }
            REG_DWORD => {
                if val.bytes.len() >= 4 {
                    let num = u32::from_le_bytes(val.bytes[0..4].try_into().unwrap_or([0; 4]));
                    RegistryValueData::Dword(num)
                } else {
                    RegistryValueData::Dword(0)
                }
            }
            REG_QWORD => {
                if val.bytes.len() >= 8 {
                    let num = u64::from_le_bytes(val.bytes[0..8].try_into().unwrap_or([0; 8]));
                    RegistryValueData::Qword(num)
                } else {
                    RegistryValueData::Qword(0)
                }
            }
            REG_BINARY => RegistryValueData::Binary(val.bytes.clone()),
            _ => RegistryValueData::Binary(val.bytes.clone()),
        }
    }

    #[cfg(windows)]
    fn decode_string_lossy(&self, bytes: &[u8]) -> String {
        let u16s: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let s = String::from_utf16_lossy(&u16s);
        s.trim_end_matches('\0').to_string()
    }

    #[cfg(windows)]
    fn decode_multi_string_lossy(&self, bytes: &[u8]) -> Vec<String> {
        let u16s: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let full_str = String::from_utf16_lossy(&u16s);
        full_str
            .split('\0')
            .filter(|s| !s.is_empty())
            .map(std::string::ToString::to_string)
            .collect()
    }

    #[cfg(windows)]
    fn handle_request(&self, req: RegistryRequest) -> Result<RegistryResponse> {
        match req {
            RegistryRequest::ListKeysAndValues { hive, path } => {
                let root = self.get_hive(&hive);
                // Try to open the key. If path is empty, we are at the hive root itself!
                let key = if path.is_empty() {
                    root
                } else {
                    root.open_subkey_with_flags(&path, KEY_READ)?
                };

                let subkeys: Vec<String> = key.enum_keys().flatten().take(1000).collect();

                let mut values = Vec::new();
                for (name, val) in key.enum_values().flatten().take(1000) {
                    let data = self.decode_value(&val);
                    values.push(RegistryValue { name, data });
                }

                Ok(RegistryResponse::KeysAndValues {
                    hive,
                    path,
                    subkeys,
                    values,
                })
            }
            RegistryRequest::CreateKey { hive, path, name } => {
                let root = self.get_hive(&hive);
                let full_path = if path.is_empty() {
                    name
                } else {
                    format!("{}\\{}", path, name)
                };
                let _ = root.create_subkey(&full_path)?;
                Ok(RegistryResponse::Success {
                    message: format!("Key '{full_path}' successfully created."),
                })
            }
            RegistryRequest::DeleteKey { hive, path, name } => {
                if name.trim().is_empty() {
                    anyhow::bail!("Cannot delete a subkey with an empty name to prevent root key corruption.");
                }
                let root = self.get_hive(&hive);
                let key = if path.is_empty() {
                    root
                } else {
                    root.open_subkey_with_flags(&path, KEY_WRITE)?
                };
                key.delete_subkey_all(&name)?;
                Ok(RegistryResponse::Success {
                    message: format!("Key '{name}' successfully deleted."),
                })
            }
            RegistryRequest::SetValue {
                hive,
                path,
                name,
                data,
            } => {
                let root = self.get_hive(&hive);
                let key = if path.is_empty() {
                    root
                } else {
                    root.open_subkey_with_flags(&path, KEY_WRITE)?
                };

                match data {
                    RegistryValueData::String(s) => {
                        key.set_value(&name, &s)?;
                    }
                    RegistryValueData::ExpandString(s) => {
                        let mut bytes: Vec<u8> =
                            s.encode_utf16().flat_map(u16::to_ne_bytes).collect();
                        // Add null terminator
                        bytes.extend_from_slice(&0u16.to_ne_bytes());
                        let rv = RegValue {
                            vtype: REG_EXPAND_SZ,
                            bytes,
                        };
                        key.set_raw_value(&name, &rv)?;
                    }
                    RegistryValueData::MultiString(strings) => {
                        let mut bytes = Vec::new();
                        for s in strings {
                            for c in s.encode_utf16() {
                                bytes.extend_from_slice(&c.to_ne_bytes());
                            }
                            bytes.extend_from_slice(&0u16.to_ne_bytes());
                        }
                        bytes.extend_from_slice(&0u16.to_ne_bytes());
                        if bytes.len() == 2 {
                            // Ensure double null-terminator for empty MultiString (4 bytes total)
                            bytes.extend_from_slice(&0u16.to_ne_bytes());
                        }
                        let rv = RegValue {
                            vtype: REG_MULTI_SZ,
                            bytes,
                        };
                        key.set_raw_value(&name, &rv)?;
                    }
                    RegistryValueData::Dword(val) => {
                        key.set_value(&name, &val)?;
                    }
                    RegistryValueData::Qword(val) => {
                        key.set_value(&name, &val)?;
                    }
                    RegistryValueData::Binary(bin) => {
                        let rv = RegValue {
                            vtype: REG_BINARY,
                            bytes: bin,
                        };
                        key.set_raw_value(&name, &rv)?;
                    }
                    RegistryValueData::None => {
                        let rv = RegValue {
                            vtype: REG_NONE,
                            bytes: Vec::new(),
                        };
                        key.set_raw_value(&name, &rv)?;
                    }
                }

                Ok(RegistryResponse::Success {
                    message: format!("Value '{name}' successfully set."),
                })
            }
            RegistryRequest::DeleteValue { hive, path, name } => {
                let root = self.get_hive(&hive);
                let key = if path.is_empty() {
                    root
                } else {
                    root.open_subkey_with_flags(&path, KEY_WRITE)?
                };
                key.delete_value(&name)?;
                Ok(RegistryResponse::Success {
                    message: format!("Value '{name}' successfully deleted."),
                })
            }
        }
    }

    #[cfg(not(windows))]
    fn handle_request(&self, _req: RegistryRequest) -> Result<RegistryResponse> {
        Ok(RegistryResponse::Error(
            "Registry operations are only supported on Windows clients.".to_string(),
        ))
    }
}

#[async_trait]
impl Plugin for RegistryPlugin {
    fn id(&self) -> u16 {
        8
    }

    fn name(&self) -> &'static str {
        "registry"
    }

    async fn handle_message(&self, action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        if action_id == ACTION_REGISTRY {
            match bincode::deserialize::<RegistryRequest>(payload) {
                Ok(req) => {
                    let response = match self.handle_request(req) {
                        Ok(resp) => resp,
                        Err(e) => RegistryResponse::Error(e.to_string()),
                    };
                    let encoded = bincode::serialize(&response)?;
                    Ok(Some(encoded))
                }
                Err(e) => {
                    tracing::error!("Failed to parse RegistryRequest: {}", e);
                    let resp = RegistryResponse::Error(e.to_string());
                    Ok(Some(bincode::serialize(&resp)?))
                }
            }
        } else {
            Ok(None)
        }
    }
}
