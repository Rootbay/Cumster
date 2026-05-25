use std::sync::Arc;
use tokio::sync::{broadcast, mpsc};
use sqlx::SqlitePool;
use dashmap::DashMap;
use crate::plugins::PluginRegistry;
use crate::auth::OperatorInfo;

/// Binary frame data for real-time relay.
#[derive(Clone, Debug)]
pub struct RdFrame {
    pub is_keyframe: bool,
    pub timestamp_ms: u64,
    pub width: u16,
    pub height: u16,
    pub wire_data: bytes::Bytes,
}

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub plugin_registry: Arc<PluginRegistry>,
    /// In-memory broadcast channels for real-time RD frame relay (HWID -> sender).
    pub frame_relays: Arc<DashMap<String, broadcast::Sender<RdFrame>>>,
    /// In-memory input channels for real-time RD input push (HWID -> sender).
    pub input_relays: Arc<DashMap<String, mpsc::UnboundedSender<Vec<u8>>>>,
    /// In-memory broadcast channels for real-time audio relay (HWID -> sender).
    pub audio_relays: Arc<DashMap<String, broadcast::Sender<Vec<u8>>>>,
    /// In-memory broadcast channels for real-time webcam frame relay (HWID -> sender).
    pub webcam_relays: Arc<DashMap<String, broadcast::Sender<RdFrame>>>,
    /// In-memory broadcast channels for real-time keylogger keystrokes (HWID -> sender).
    pub keylogger_relays: Arc<DashMap<String, broadcast::Sender<String>>>,
    /// In-memory broadcast channels for real-time chat messages (HWID -> sender).
    pub chat_relays: Arc<DashMap<String, broadcast::Sender<shared::models::chat::ChatMessage>>>,
    /// In-memory cache for operator sessions (Token -> `OperatorInfo`).
    pub operator_sessions: Arc<DashMap<String, OperatorInfo>>,
    /// In-memory cache for active client check-ins (HWID -> Last Seen).
    pub active_clients: Arc<DashMap<String, std::time::Instant>>,
    /// Offline GeoIP City database reader.
    pub geoip_city: Arc<Option<maxminddb::Reader<Vec<u8>>>>,
    /// Offline GeoIP ASN database reader.
    pub geoip_asn: Arc<Option<maxminddb::Reader<Vec<u8>>>>,
    /// Sender to trigger QUIC listener restart/update bind address.
    pub quic_addr_tx: Arc<tokio::sync::watch::Sender<std::net::SocketAddr>>,
    /// In-memory cache for window watcher rules (HWID -> Vec<(rule_id, pattern)>).
    pub window_watcher_rules_cache: Arc<DashMap<String, Vec<(i64, String)>>>,
    /// In-memory cache for active alerts (Key: (HWID, window_title, pattern) -> timestamp).
    pub window_watcher_alerts_cache: Arc<DashMap<(String, String, String), std::time::Instant>>,
}

