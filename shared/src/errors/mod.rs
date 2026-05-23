//! Structured error types for the protocol.
//!
//! These enums cross the network boundary (serialized via bincode/serde) and
//! provide typed error propagation from client → server → UI instead of
//! opaque `anyhow` string errors.

use serde::{Deserialize, Serialize};

// ─── Error Codes ───

/// Numeric error codes for common failure modes.
/// These are wire-stable — never change existing values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u16)]
pub enum ErrorCode {
    // Protocol (1xx)
    Unknown = 100,
    FrameTooLarge = 101,
    FrameMalformed = 102,
    DeserializeFailed = 103,
    SerializeFailed = 104,
    StreamClosed = 105,
    Timeout = 106,

    // Auth (2xx)
    Unauthorized = 200,
    Forbidden = 201,
    TokenExpired = 202,
    InvalidCredentials = 203,

    // Plugin (3xx)
    PluginNotFound = 300,
    PluginExecFailed = 301,
    ActionNotSupported = 302,

    // File Manager (4xx)
    FileNotFound = 400,
    PermissionDenied = 401,
    IoError = 402,
    PathTooLong = 403,
    DiskFull = 404,
    AlreadyExists = 405,

    // Network (5xx)
    ConnectionFailed = 500,
    DnsResolutionFailed = 501,
    TlsHandshakeFailed = 502,
    EndpointClosed = 503,

    // Client (6xx)
    ClientNotFound = 600,
    ClientOffline = 601,
    TaskQueueFull = 602,

    // Server (7xx)
    DatabaseError = 700,
    InternalError = 701,
    ConfigInvalid = 702,
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "E{:03}", *self as u16)
    }
}

// ─── Protocol Error ───

/// Top-level error enum that crosses the wire between client and server.
///
/// Serializable via bincode/serde for transport over QUIC.
/// Contains an error code, human-readable message, and optional context.
#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
pub enum ProtocolError {
    #[error("[{code}] {message}")]
    Coded {
        code: ErrorCode,
        message: String,
        /// Optional structured context (e.g. file path, plugin id).
        context: Option<ErrorContext>,
    },

    #[error("transport: {0}")]
    Transport(String),

    #[error("internal: {0}")]
    Internal(String),
}

/// Optional structured context attached to a `ProtocolError::Coded`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorContext {
    /// The plugin that originated the error (if applicable).
    pub plugin_id: Option<u16>,
    /// Related file path (if applicable).
    pub path: Option<String>,
    /// The HWID of the client (if applicable).
    pub hwid: Option<String>,
    /// Arbitrary key-value pairs for extra detail.
    pub extra: Option<std::collections::HashMap<String, String>>,
}

impl ErrorContext {
    #[must_use] 
    pub fn plugin(id: u16) -> Self {
        Self {
            plugin_id: Some(id),
            path: None,
            hwid: None,
            extra: None,
        }
    }

    pub fn path(p: impl Into<String>) -> Self {
        Self {
            plugin_id: None,
            path: Some(p.into()),
            hwid: None,
            extra: None,
        }
    }

    pub fn client(hwid: impl Into<String>) -> Self {
        Self {
            plugin_id: None,
            path: None,
            hwid: Some(hwid.into()),
            extra: None,
        }
    }
}

// ─── Constructor Helpers ───

impl ProtocolError {
    /// Create a coded error with no additional context.
    pub fn coded(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Coded {
            code,
            message: message.into(),
            context: None,
        }
    }

    /// Create a coded error with context.
    pub fn with_context(code: ErrorCode, message: impl Into<String>, ctx: ErrorContext) -> Self {
        Self::Coded {
            code,
            message: message.into(),
            context: Some(ctx),
        }
    }

    /// Wrap any `std::io::Error` into a typed file I/O error.
    #[must_use] 
    pub fn from_io(err: std::io::Error, path: &str) -> Self {
        let code = match err.kind() {
            std::io::ErrorKind::NotFound => ErrorCode::FileNotFound,
            std::io::ErrorKind::PermissionDenied => ErrorCode::PermissionDenied,
            std::io::ErrorKind::AlreadyExists => ErrorCode::AlreadyExists,
            _ => ErrorCode::IoError,
        };
        Self::with_context(code, err.to_string(), ErrorContext::path(path))
    }

    /// Extract the error code (if present).
    #[must_use] 
    pub fn code(&self) -> Option<ErrorCode> {
        match self {
            Self::Coded { code, .. } => Some(*code),
            _ => None,
        }
    }

    /// True if this error is retryable (transport / timeout).
    #[must_use] 
    pub fn is_retryable(&self) -> bool {
        matches!(
            self.code(),
            Some(ErrorCode::Timeout | ErrorCode::ConnectionFailed | ErrorCode::StreamClosed)
        )
    }
}

// ─── Conversions ───

impl From<std::io::Error> for ProtocolError {
    fn from(err: std::io::Error) -> Self {
        Self::coded(ErrorCode::IoError, err.to_string())
    }
}

impl From<bincode::Error> for ProtocolError {
    fn from(err: bincode::Error) -> Self {
        Self::coded(ErrorCode::DeserializeFailed, err.to_string())
    }
}

// ─── Result Alias ───

/// Convenience alias for results that carry a `ProtocolError`.
pub type ProtocolResult<T> = std::result::Result<T, ProtocolError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;

    #[test]
    fn test_error_code_display() {
        assert_eq!(ErrorCode::Unknown.to_string(), "E100");
        assert_eq!(ErrorCode::Unauthorized.to_string(), "E200");
        assert_eq!(ErrorCode::DatabaseError.to_string(), "E700");
    }

    #[test]
    fn test_protocol_error_coded() {
        let err = ProtocolError::coded(ErrorCode::Forbidden, "access denied");
        assert_eq!(err.code(), Some(ErrorCode::Forbidden));
        assert_eq!(err.to_string(), "[E201] access denied");
    }

    #[test]
    fn test_protocol_error_with_context() {
        let ctx = ErrorContext::plugin(42);
        let err = ProtocolError::with_context(ErrorCode::PluginNotFound, "plugin not loaded", ctx);
        
        assert_eq!(err.code(), Some(ErrorCode::PluginNotFound));
        if let ProtocolError::Coded { context, .. } = &err {
            let ctx_unwrapped = context.as_ref().unwrap();
            assert_eq!(ctx_unwrapped.plugin_id, Some(42));
            assert!(ctx_unwrapped.path.is_none());
            assert!(ctx_unwrapped.hwid.is_none());
        } else {
            panic!("Expected ProtocolError::Coded");
        }
    }

    #[test]
    fn test_protocol_error_from_io() {
        // Test NotFound -> FileNotFound
        let io_not_found = std::io::Error::new(ErrorKind::NotFound, "file missing");
        let err_not_found = ProtocolError::from_io(io_not_found, "test_file.txt");
        assert_eq!(err_not_found.code(), Some(ErrorCode::FileNotFound));
        if let ProtocolError::Coded { context, .. } = &err_not_found {
            assert_eq!(context.as_ref().unwrap().path.as_deref(), Some("test_file.txt"));
        } else {
            panic!("Expected ProtocolError::Coded");
        }

        // Test PermissionDenied -> PermissionDenied
        let io_perm = std::io::Error::new(ErrorKind::PermissionDenied, "denied");
        let err_perm = ProtocolError::from_io(io_perm, "test_file.txt");
        assert_eq!(err_perm.code(), Some(ErrorCode::PermissionDenied));

        // Test AlreadyExists -> AlreadyExists
        let io_exists = std::io::Error::new(ErrorKind::AlreadyExists, "exists");
        let err_exists = ProtocolError::from_io(io_exists, "test_file.txt");
        assert_eq!(err_exists.code(), Some(ErrorCode::AlreadyExists));

        // Test other -> IoError
        let io_other = std::io::Error::other("other error");
        let err_other = ProtocolError::from_io(io_other, "test_file.txt");
        assert_eq!(err_other.code(), Some(ErrorCode::IoError));
    }

    #[test]
    fn test_protocol_error_is_retryable() {
        let err_timeout = ProtocolError::coded(ErrorCode::Timeout, "timeout");
        assert!(err_timeout.is_retryable());

        let err_conn = ProtocolError::coded(ErrorCode::ConnectionFailed, "conn failed");
        assert!(err_conn.is_retryable());

        let err_stream = ProtocolError::coded(ErrorCode::StreamClosed, "stream closed");
        assert!(err_stream.is_retryable());

        let err_unauth = ProtocolError::coded(ErrorCode::Unauthorized, "unauth");
        assert!(!err_unauth.is_retryable());

        let err_transport = ProtocolError::Transport("transport error".to_string());
        assert!(!err_transport.is_retryable());
    }

    #[test]
    fn test_protocol_error_conversions() {
        let io_err = std::io::Error::new(ErrorKind::ConnectionAborted, "aborted");
        let err: ProtocolError = io_err.into();
        assert_eq!(err.code(), Some(ErrorCode::IoError));
    }
}
