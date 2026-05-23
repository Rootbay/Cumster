use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RegistryHive {
    ClassesRoot,
    CurrentUser,
    LocalMachine,
    Users,
    CurrentConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RegistryValueData {
    String(String),
    ExpandString(String),
    MultiString(Vec<String>),
    Dword(u32),
    Qword(u64),
    Binary(Vec<u8>),
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegistryValue {
    pub name: String,
    pub data: RegistryValueData,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RegistryRequest {
    ListKeysAndValues {
        hive: RegistryHive,
        path: String,
    },
    CreateKey {
        hive: RegistryHive,
        path: String,
        name: String,
    },
    DeleteKey {
        hive: RegistryHive,
        path: String,
        name: String,
    },
    SetValue {
        hive: RegistryHive,
        path: String,
        name: String,
        data: RegistryValueData,
    },
    DeleteValue {
        hive: RegistryHive,
        path: String,
        name: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RegistryResponse {
    KeysAndValues {
        hive: RegistryHive,
        path: String,
        subkeys: Vec<String>,
        values: Vec<RegistryValue>,
    },
    Success {
        message: String,
    },
    Error(String),
}
