use crate::components::settings::ServerConfig;
use crate::services::{auth, storage};
use leptos::prelude::*;
use leptos::task::spawn_local;
use log::{error, info};
use web_sys::window;

const STORAGE_KEY_CODE_VERIFIER: &str = "oauth_code_verifier";
const STORAGE_KEY_CLIENT_ID: &str = "oauth_client_id";

#[component]
pub fn Login() -> impl IntoView {
    let (error_msg, set_error_msg) = signal::<Option<String>>(None);
    let (is_loading, set_is_loading) = signal(false);
    let (has_config, set_has_config) = signal(false);

    // Check if we have saved configuration
    Effect::new(move |_| {
        let has_saved = storage::load_server_url().is_some();
        set_has_config.set(has_saved);
    });

    let handle_config_submit = move |url: String, manual_config: Option<storage::ClientConfig>| {
        if url.is_empty() {
            set_error_msg.set(Some("Please enter a server URL".to_string()));
            return;
        }

        set_is_loading.set(true);
        set_error_msg.set(None);

        spawn_local(async move {
            match initiate_oauth_flow(&url, manual_config).await {
                Ok(_) => {
                    // OAuth flow initiated, user will be redirected
                }
                Err(e) => {
                    error!("OAuth initiation failed: {}", e);
                    set_error_msg.set(Some(e));
                    set_is_loading.set(false);
                }
            }
        });
    };

    let handle_login = move |_| {
        // Get saved server URL and client config
        let url = match storage::load_server_url() {
            Some(u) => u,
            None => {
                set_error_msg.set(Some("Please configure server URL first".to_string()));
                return;
            }
        };

        let manual_config = storage::load_client_config();

        set_is_loading.set(true);
        set_error_msg.set(None);

        spawn_local(async move {
            match initiate_oauth_flow(&url, manual_config).await {
                Ok(_) => {
                    // OAuth flow initiated, user will be redirected
                }
                Err(e) => {
                    error!("OAuth initiation failed: {}", e);
                    set_error_msg.set(Some(e));
                    set_is_loading.set(false);
                }
            }
        });
    };

    view! {
        <div class="login-container">
            <div class="login-card">
                <h1>"Stalwart Webmail"</h1>
                <p class="subtitle">"Sign in to your account"</p>

                <ServerConfig
                    on_submit=handle_config_submit
                    disabled=is_loading.get()
                    error_msg=error_msg.get()
                />

                {move || has_config.get().then(|| view! {
                    <button
                        class="login-button"
                        on:click=handle_login
                        disabled=move || is_loading.get()
                    >
                        {move || if is_loading.get() {
                            "Connecting..."
                        } else {
                            "Login with Stalwart"
                        }}
                    </button>
                })}
            </div>
        </div>
    }
}

/// Initiate OAuth flow
async fn initiate_oauth_flow(
    server_url: &str,
    manual_config: Option<storage::ClientConfig>,
) -> Result<(), String> {
    info!("Initiating OAuth flow for {}", server_url);

    // Discover OAuth configuration
    let config = auth::discover_oauth_config(server_url).await?;

    let redirect_uri = auth::get_redirect_uri()?;

    // Determine client ID to use
    let client_id = if let Some(manual) = manual_config {
        info!(
            "Using manually configured OAuth client: {}",
            manual.client_id
        );
        manual.client_id
    } else if let Some(registration_endpoint) = &config.registration_endpoint {
        info!("Auto-registering OAuth client");
        let client_info = auth::register_client(registration_endpoint, &redirect_uri).await?;
        client_info.client_id
    } else {
        // Use a static client ID for public clients
        info!("Using default client ID (no registration endpoint available)");
        "stalwart-webmail".to_string()
    };

    // Save client ID and server URL
    if let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(STORAGE_KEY_CLIENT_ID, &client_id);
        let _ = storage::save_server_url(server_url);
    }

    // Build authorization URL with PKCE
    let (auth_url, code_verifier) =
        auth::build_authorization_url(&config, &client_id, &redirect_uri)?;

    // Save code verifier for later use in callback
    if let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) {
        storage
            .set_item(STORAGE_KEY_CODE_VERIFIER, &code_verifier)
            .map_err(|_| "Failed to save code verifier")?;
    }

    info!("Redirecting to authorization endpoint");

    // Redirect to authorization endpoint
    if let Some(window) = window() {
        window
            .location()
            .set_href(&auth_url)
            .map_err(|_| "Failed to redirect to authorization endpoint")?;
    }

    Ok(())
}
