use serde::{Deserialize, Serialize};
use web_sys::window;

const STORAGE_KEY_TOKENS: &str = "stalwart_tokens";
const STORAGE_KEY_SERVER_URL: &str = "stalwart_server_url";
const STORAGE_KEY_CLIENT_CONFIG: &str = "stalwart_client_config";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenData {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64, // Unix timestamp
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientConfig {
    pub client_id: String,
    pub client_secret: Option<String>,
}

/// Get localStorage instance
fn get_storage() -> Option<web_sys::Storage> {
    window()?.local_storage().ok()?
}

/// Save tokens to localStorage
pub fn save_tokens(tokens: &TokenData) -> Result<(), String> {
    let storage = get_storage().ok_or("localStorage not available")?;
    let json = serde_json::to_string(tokens).map_err(|e| e.to_string())?;
    storage
        .set_item(STORAGE_KEY_TOKENS, &json)
        .map_err(|_| "Failed to save tokens".to_string())
}

/// Load tokens from localStorage
pub fn load_tokens() -> Option<TokenData> {
    let storage = get_storage()?;
    let json = storage.get_item(STORAGE_KEY_TOKENS).ok()??;
    serde_json::from_str(&json).ok()
}

/// Clear tokens from localStorage
pub fn clear_tokens() {
    if let Some(storage) = get_storage() {
        let _ = storage.remove_item(STORAGE_KEY_TOKENS);
    }
}

/// Save server URL to localStorage
pub fn save_server_url(url: &str) -> Result<(), String> {
    let storage = get_storage().ok_or("localStorage not available")?;
    storage
        .set_item(STORAGE_KEY_SERVER_URL, url)
        .map_err(|_| "Failed to save server URL".to_string())
}

/// Load server URL from localStorage
pub fn load_server_url() -> Option<String> {
    let storage = get_storage()?;
    storage.get_item(STORAGE_KEY_SERVER_URL).ok()?
}

/// Clear server URL from localStorage
pub fn clear_server_url() {
    if let Some(storage) = get_storage() {
        let _ = storage.remove_item(STORAGE_KEY_SERVER_URL);
    }
}

/// Save client configuration to localStorage
pub fn save_client_config(config: &ClientConfig) -> Result<(), String> {
    let storage = get_storage().ok_or("localStorage not available")?;
    let json = serde_json::to_string(config).map_err(|e| e.to_string())?;
    storage
        .set_item(STORAGE_KEY_CLIENT_CONFIG, &json)
        .map_err(|_| "Failed to save client config".to_string())
}

/// Load client configuration from localStorage
pub fn load_client_config() -> Option<ClientConfig> {
    let storage = get_storage()?;
    let json = storage.get_item(STORAGE_KEY_CLIENT_CONFIG).ok()??;
    serde_json::from_str(&json).ok()
}

/// Clear client configuration from localStorage
pub fn clear_client_config() {
    if let Some(storage) = get_storage() {
        let _ = storage.remove_item(STORAGE_KEY_CLIENT_CONFIG);
    }
}

/// Clear all auth-related data
pub fn clear_all() {
    clear_tokens();
    clear_server_url();
    // Note: We don't clear client_config on logout, as it's a user preference
}
