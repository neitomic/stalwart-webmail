use crate::contexts::auth_context::use_auth;
use crate::services::{auth, storage};
use leptos::prelude::*;
use leptos::task::spawn_local;
use log::{error, info};
use web_sys::window;

const STORAGE_KEY_CODE_VERIFIER: &str = "oauth_code_verifier";
const STORAGE_KEY_CLIENT_ID: &str = "oauth_client_id";

#[component]
pub fn Login() -> impl IntoView {
    let (server_url, set_server_url) = signal(String::new());
    let (error_msg, set_error_msg) = signal::<Option<String>>(None);
    let (is_loading, set_is_loading) = signal(false);
    let (show_advanced, set_show_advanced) = signal(false);
    let (use_manual_client, set_use_manual_client) = signal(false);
    let (client_id, set_client_id) = signal(String::new());
    let (client_secret, set_client_secret) = signal(String::new());

    // Load saved server URL and client config on mount
    Effect::new(move |_| {
        if let Some(saved_url) = storage::load_server_url() {
            set_server_url.set(saved_url);
        }
        if let Some(config) = storage::load_client_config() {
            set_use_manual_client.set(true);
            set_client_id.set(config.client_id);
            if let Some(secret) = config.client_secret {
                set_client_secret.set(secret);
            }
        }
    });

    let handle_login = move |_| {
        let url = server_url.get().trim().to_string();
        if url.is_empty() {
            set_error_msg.set(Some("Please enter a server URL".to_string()));
            return;
        }

        // Save client config if using manual client
        let manual_config = if use_manual_client.get() {
            let id = client_id.get().trim().to_string();
            if id.is_empty() {
                set_error_msg.set(Some("Please enter a client ID".to_string()));
                return;
            }

            let config = storage::ClientConfig {
                client_id: id,
                client_secret: {
                    let secret = client_secret.get().trim().to_string();
                    if secret.is_empty() {
                        None
                    } else {
                        Some(secret)
                    }
                },
            };

            // Save config to localStorage
            if let Err(e) = storage::save_client_config(&config) {
                error!("Failed to save client config: {}", e);
            }

            Some(config)
        } else {
            // Clear any saved client config
            storage::clear_client_config();
            None
        };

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

                {move || error_msg.get().map(|msg| view! {
                    <div class="error-message">
                        {msg}
                    </div>
                })}

                <div class="form-group">
                    <label for="server-url">"Server URL"</label>
                    <input
                        type="text"
                        id="server-url"
                        placeholder="https://mail.example.com"
                        value=move || server_url.get()
                        on:input=move |ev| set_server_url.set(event_target_value(&ev))
                        disabled=move || is_loading.get()
                    />
                </div>

                <div class="advanced-toggle">
                    <button
                        type="button"
                        class="link-button"
                        on:click=move |_| set_show_advanced.set(!show_advanced.get())
                        disabled=move || is_loading.get()
                    >
                        {move || if show_advanced.get() {
                            "▼ Hide advanced options"
                        } else {
                            "▶ Show advanced options"
                        }}
                    </button>
                </div>

                {move || show_advanced.get().then(|| view! {
                    <div class="advanced-options">
                        <div class="form-group checkbox-group">
                            <label>
                                <input
                                    type="checkbox"
                                    checked=move || use_manual_client.get()
                                    on:change=move |ev| set_use_manual_client.set(event_target_checked(&ev))
                                    disabled=move || is_loading.get()
                                />
                                " Use custom OAuth client"
                            </label>
                            <p class="help-text">"By default, the app will auto-register with the server. Enable this to use a pre-registered OAuth client."</p>
                        </div>

                        {move || use_manual_client.get().then(|| view! {
                            <>
                                <div class="form-group">
                                    <label for="client-id">"Client ID"</label>
                                    <input
                                        type="text"
                                        id="client-id"
                                        placeholder="my-oauth-client"
                                        value=move || client_id.get()
                                        on:input=move |ev| set_client_id.set(event_target_value(&ev))
                                        disabled=move || is_loading.get()
                                    />
                                </div>

                                <div class="form-group">
                                    <label for="client-secret">"Client Secret (optional)"</label>
                                    <input
                                        type="password"
                                        id="client-secret"
                                        placeholder="Leave empty for public client"
                                        value=move || client_secret.get()
                                        on:input=move |ev| set_client_secret.set(event_target_value(&ev))
                                        disabled=move || is_loading.get()
                                    />
                                </div>
                            </>
                        })}
                    </div>
                })}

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
