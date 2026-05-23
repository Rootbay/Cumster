use serde::{Deserialize, Serialize};

/// Action sent from the server to the client to control/run the network benchmark.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NetworkBenchAction {
    /// Start a network benchmark with the specified configuration.
    Start {
        /// Number of ping cycles to measure latency (default 20)
        ping_count: u32,
        /// Number of upload/download chunks to send (default 10 = 5MB)
        chunk_count: u32,
        /// Size of each chunk in bytes (default 512KB = 524,288 bytes)
        chunk_size: u32,
    },
    /// A ping packet sent to measure RTT.
    Ping {
        seq: u32,
        timestamp_ms: u64,
    },
    /// Start the upload benchmark (client streams to server).
    UploadStart {
        total_chunks: u32,
        chunk_size: u32,
    },
    /// Start the download benchmark (server streams to client).
    DownloadStart {
        total_chunks: u32,
        chunk_size: u32,
    },
}

/// Response sent from the client back to the server, or vice versa, during the benchmark.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NetworkBenchResponse {
    /// Echo back a ping packet.
    PingEcho {
        seq: u32,
        timestamp_ms: u64,
    },
    /// An upload chunk sent from client to server.
    UploadChunk {
        seq: u32,
        data: Vec<u8>,
    },
    /// Server signals upload phase finished and reports its calculated speed.
    UploadFinished {
        bytes_received: u64,
        duration_ms: u64,
        upload_mbps: f64,
    },
    /// A download chunk sent from server to client.
    DownloadChunk {
        seq: u32,
        data: Vec<u8>,
    },
    /// The final benchmark results sent from client to server.
    ResultSummary {
        rtt_min_ms: f64,
        rtt_max_ms: f64,
        rtt_avg_ms: f64,
        jitter_ms: f64,
        upload_mbps: f64,
        download_mbps: f64,
    },
}
