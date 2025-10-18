use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use web_sys::{window, UrlSearchParams};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthConfig {
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub registration_endpoint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientInfo {
    pub client_id: String,
    pub client_secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub token_type: String,
}

/// Discover OAuth configuration from well-known endpoint
pub async fn discover_oauth_config(server_url: &str) -> Result<OAuthConfig, String> {
    let discovery_url = format!("{}/.well-known/oauth-authorization-server", server_url);

    let response = Request::get(&discovery_url)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch OAuth config: {}", e))?;

    if !response.ok() {
        return Err(format!("OAuth discovery failed: {}", response.status()));
    }

    response
        .json::<OAuthConfig>()
        .await
        .map_err(|e| format!("Failed to parse OAuth config: {}", e))
}

/// Generate a random string for PKCE code verifier
fn generate_random_string(length: usize) -> String {
    let mut bytes = vec![0u8; length];
    getrandom::getrandom(&mut bytes).expect("Failed to generate random bytes");
    URL_SAFE_NO_PAD.encode(&bytes)
}

/// Generate PKCE code challenge from verifier
fn generate_code_challenge(verifier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let hash = hasher.finalize();
    URL_SAFE_NO_PAD.encode(&hash)
}

/// Register OAuth client dynamically (if supported)
pub async fn register_client(
    registration_endpoint: &str,
    redirect_uri: &str,
) -> Result<ClientInfo, String> {
    let registration_data = serde_json::json!({
        "client_name": "Stalwart Webmail",
        "redirect_uris": [redirect_uri],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
    });

    let response = Request::post(registration_endpoint)
        .header("Content-Type", "application/json")
        .body(registration_data.to_string())
        .map_err(|e| format!("Failed to build request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Failed to register client: {}", e))?;

    if !response.ok() {
        return Err(format!("Client registration failed: {}", response.status()));
    }

    response
        .json::<ClientInfo>()
        .await
        .map_err(|e| format!("Failed to parse client info: {}", e))
}

/// Build authorization URL with PKCE
pub fn build_authorization_url(
    config: &OAuthConfig,
    client_id: &str,
    redirect_uri: &str,
) -> Result<(String, String), String> {
    let code_verifier = generate_random_string(32);
    let code_challenge = generate_code_challenge(&code_verifier);
    let state = generate_random_string(16);

    let mut url = config.authorization_endpoint.clone();
    url.push_str("?response_type=code");
    url.push_str(&format!("&client_id={}", urlencoding::encode(client_id)));
    url.push_str(&format!(
        "&redirect_uri={}",
        urlencoding::encode(redirect_uri)
    ));
    url.push_str("&scope=openid%20profile%20email");
    url.push_str(&format!("&state={}", state));
    url.push_str(&format!("&code_challenge={}", code_challenge));
    url.push_str("&code_challenge_method=S256");

    Ok((url, code_verifier))
}

/// Exchange authorization code for tokens
pub async fn exchange_code_for_tokens(
    token_endpoint: &str,
    code: &str,
    code_verifier: &str,
    redirect_uri: &str,
    client_id: &str,
) -> Result<TokenResponse, String> {
    let body = format!(
        "grant_type=authorization_code&code={}&redirect_uri={}&client_id={}&code_verifier={}",
        urlencoding::encode(code),
        urlencoding::encode(redirect_uri),
        urlencoding::encode(client_id),
        urlencoding::encode(code_verifier)
    );

    let response = Request::post(token_endpoint)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .map_err(|e| format!("Failed to build request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Failed to exchange code: {}", e))?;

    if !response.ok() {
        return Err(format!("Token exchange failed: {}", response.status()));
    }

    response
        .json::<TokenResponse>()
        .await
        .map_err(|e| format!("Failed to parse token response: {}", e))
}

/// Refresh access token using refresh token
pub async fn refresh_access_token(
    token_endpoint: &str,
    refresh_token: &str,
    client_id: &str,
) -> Result<TokenResponse, String> {
    let body = format!(
        "grant_type=refresh_token&refresh_token={}&client_id={}",
        urlencoding::encode(refresh_token),
        urlencoding::encode(client_id)
    );

    let response = Request::post(token_endpoint)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .map_err(|e| format!("Failed to build request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Failed to refresh token: {}", e))?;

    if !response.ok() {
        return Err(format!("Token refresh failed: {}", response.status()));
    }

    response
        .json::<TokenResponse>()
        .await
        .map_err(|e| format!("Failed to parse token response: {}", e))
}

/// Get current redirect URI
pub fn get_redirect_uri() -> Result<String, String> {
    let window = window().ok_or("No window object")?;
    let location = window.location();
    let origin = location.origin().map_err(|_| "Failed to get origin")?;
    Ok(format!("{}/callback", origin))
}

/// Parse OAuth callback parameters
pub fn parse_callback_params() -> Result<(String, Option<String>), String> {
    let window = window().ok_or("No window object")?;
    let location = window.location();
    let search = location
        .search()
        .map_err(|_| "Failed to get search params")?;

    let params =
        UrlSearchParams::new_with_str(&search).map_err(|_| "Failed to parse URL params")?;

    let code = params.get("code").ok_or("Missing 'code' parameter")?;

    let error = params.get("error");

    Ok((code, error))
}
