use dioxus::prelude::*;
use shared::models::auth::OperatorInfo;

#[derive(Clone, Copy)]
pub struct AuthState {
    pub token: Signal<Option<String>>,
    pub operator: Signal<Option<OperatorInfo>>,
    pub checked_persistence: Signal<bool>,
}

impl Default for AuthState {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthState {
    pub fn new() -> Self {
        Self {
            token: Signal::new(None),
            operator: Signal::new(None),
            checked_persistence: Signal::new(false),
        }
    }

    pub fn is_authenticated(&self) -> bool {
        self.token.read().is_some()
    }

    pub fn build_client(token: &str) -> Option<reqwest::Client> {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            "Authorization",
            reqwest::header::HeaderValue::from_str(&format!("Bearer {}", token)).ok()?,
        );
        reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .ok()
    }

    pub fn api_client(&self) -> Option<reqwest::Client> {
        let token = self.token.read().clone()?;
        Self::build_client(&token)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn get_secure_token() -> Option<String> {
        let msg = "get_secure_token: Accessing keyring entry 'cumster-c2' / 'auth_token'...";
        tracing::info!("{}", msg);
        log_to_file(msg);
        match keyring::Entry::new("cumster-c2", "auth_token") {
            Ok(entry) => match entry.get_password() {
                Ok(pass) => {
                    let msg = "get_secure_token: Successfully retrieved password from keyring.";
                    tracing::info!("{}", msg);
                    log_to_file(msg);
                    Some(pass)
                }
                Err(e) => {
                    let msg = format!("get_secure_token: Failed to get password from keyring: {:?}", e);
                    tracing::warn!("{}", msg);
                    log_to_file(&msg);
                    None
                }
            },
            Err(e) => {
                let msg = format!("get_secure_token: Failed to create keyring entry: {:?}", e);
                tracing::warn!("{}", msg);
                log_to_file(&msg);
                None
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_secure_token(token: &str) {
        let msg = "set_secure_token: Writing token to keyring entry 'cumster-c2' / 'auth_token'...";
        tracing::info!("{}", msg);
        log_to_file(msg);
        match keyring::Entry::new("cumster-c2", "auth_token") {
            Ok(entry) => {
                if let Err(e) = entry.set_password(token) {
                    let msg = format!("set_secure_token: Failed to set password in keyring: {:?}", e);
                    tracing::error!("{}", msg);
                    log_to_file(&msg);
                } else {
                    let msg = "set_secure_token: Successfully set secure token in keyring.";
                    tracing::info!("{}", msg);
                    log_to_file(msg);
                }
            }
            Err(e) => {
                let msg = format!("set_secure_token: Failed to create keyring entry for setting: {:?}", e);
                tracing::error!("{}", msg);
                log_to_file(&msg);
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn delete_secure_token() {
        let msg = "delete_secure_token: Deleting keyring entry 'cumster-c2' / 'auth_token'...";
        tracing::info!("{}", msg);
        log_to_file(msg);
        match keyring::Entry::new("cumster-c2", "auth_token") {
            Ok(entry) => {
                if let Err(e) = entry.delete_credential() {
                    let msg = format!("delete_secure_token: Failed to delete password from keyring (might not exist): {:?}", e);
                    tracing::warn!("{}", msg);
                    log_to_file(&msg);
                } else {
                    let msg = "delete_secure_token: Successfully deleted secure token from keyring.";
                    tracing::info!("{}", msg);
                    log_to_file(msg);
                }
            }
            Err(e) => {
                let msg = format!("delete_secure_token: Failed to create keyring entry for deletion: {:?}", e);
                tracing::warn!("{}", msg);
                log_to_file(&msg);
            }
        }
    }

    pub async fn restore_session(mut self) {
        if *self.checked_persistence.read() {
            return;
        }
        
        #[cfg(target_arch = "wasm32")]
        {
            let msg = "restore_session: Running on WASM (Web target)";
            tracing::info!("{}", msg);
            log_to_file(msg);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let msg = "restore_session: Running on NATIVE (Desktop target)";
            tracing::info!("{}", msg);
            log_to_file(msg);
        }

        let mut token_opt = None;

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(t) = Self::get_secure_token() {
                let msg = "restore_session: Found secure token in native keyring.";
                tracing::info!("{}", msg);
                log_to_file(msg);
                token_opt = Some(t);
            } else {
                let msg = "restore_session: No secure token found in native keyring.";
                tracing::info!("{}", msg);
                log_to_file(msg);
            }
        }

        if token_opt.is_none() {
            let msg = "restore_session: Checking localStorage for session token...";
            tracing::info!("{}", msg);
            log_to_file(msg);
            let eval = document::eval("return localStorage.getItem('cumster_token') || '';");
            match eval.await {
                Ok(val) => {
                    let msg = format!("restore_session: localStorage.getItem returned: {:?}", val);
                    tracing::info!("{}", msg);
                    log_to_file(&msg);
                    if let Some(token_str) = val.as_str() {
                        if !token_str.is_empty() {
                            token_opt = Some(token_str.to_string());
                        } else {
                            let msg = "restore_session: No token found in localStorage (empty string)";
                            tracing::info!("{}", msg);
                            log_to_file(msg);
                        }
                    }
                }
                Err(e) => {
                    let msg = format!("restore_session: Failed to evaluate localStorage.getItem: {:?}", e);
                    tracing::error!("{}", msg);
                    log_to_file(&msg);
                }
            }
        }

        if let Some(token_str) = token_opt {
            let api_url = Self::api_url();
            let msg = format!("restore_session: Validating token with API: {}/api/auth/me", api_url);
            tracing::info!("{}", msg);
            log_to_file(&msg);
            if let Some(client) = Self::build_client(&token_str) {
                match client.get(format!("{}/api/auth/me", api_url)).send().await {
                    Ok(resp) => {
                        let msg = format!("restore_session: API response status: {}", resp.status());
                        tracing::info!("{}", msg);
                        log_to_file(&msg);
                        if resp.status().is_success() {
                            if let Ok(op) = resp.json::<OperatorInfo>().await {
                                let msg = format!("restore_session: Session successfully restored for user: {}", op.username);
                                tracing::info!("{}", msg);
                                log_to_file(&msg);
                                self.token.set(Some(token_str.to_string()));
                                self.operator.set(Some(op));
                                #[cfg(not(target_arch = "wasm32"))]
                                {
                                    let msg = "restore_session: Syncing token back to secure keyring...";
                                    tracing::info!("{}", msg);
                                    log_to_file(msg);
                                    Self::set_secure_token(&token_str);
                                }
                            } else {
                                let msg = "restore_session: Failed to parse OperatorInfo from response";
                                tracing::error!("{}", msg);
                                log_to_file(msg);
                                let _ = document::eval("localStorage.removeItem('cumster_token');").await;
                                #[cfg(not(target_arch = "wasm32"))]
                                Self::delete_secure_token();
                            }
                        } else {
                            let msg = "restore_session: API validation failed (unauthorized status)";
                            tracing::warn!("{}", msg);
                            log_to_file(msg);
                            let _ = document::eval("localStorage.removeItem('cumster_token');").await;
                            #[cfg(not(target_arch = "wasm32"))]
                            Self::delete_secure_token();
                        }
                    }
                    Err(e) => {
                        let msg = format!("restore_session: Failed to connect to API server: {:?}", e);
                        tracing::error!("{}", msg);
                        log_to_file(&msg);
                    }
                }
            }
        }

        self.checked_persistence.set(true);
    }

    pub fn api_url() -> String {
        std::env::var("C2_API_URL").unwrap_or_else(|_| "http://127.0.0.1:8081".to_string())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn log_to_file(msg: &str) {
    use std::io::Write;
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("c:\\Users\\hellich\\Desktop\\Cumster\\cumster_gui.log")
    {
        let _ = writeln!(file, "[{}] {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), msg);
    }
}

#[cfg(target_arch = "wasm32")]
fn log_to_file(_msg: &str) {
    // No-op on WASM
}

#[cfg(test)]
mod tests {

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn test_secure_token_persistence() {
        let test_token = "verification-test-token-value";
        
        let entry = keyring::Entry::new("cumster-c2-test", "auth_token").unwrap();
        let _ = entry.set_password(test_token);
        
        let retrieved = entry.get_password();
        assert_eq!(retrieved.as_deref().ok(), Some(test_token));
        
        let _ = entry.delete_credential();
    }
}
