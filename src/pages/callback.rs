use crate::contexts::auth_context::{set_auth_state, use_auth};
use crate::services::{auth, storage};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;
use log::{error, info};
use web_sys::window;

const STORAGE_KEY_CODE_VERIFIER: &str = "oauth_code_verifier";
const STORAGE_KEY_CLIENT_ID: &str = "oauth_client_id";

#[component]
pub fn Callback() -> impl IntoView {
    let auth_ctx = use_auth();
    let (status, set_status) = signal("Processing login...".to_string());

    // Handle OAuth callback on mount
    Effect::new({
        let set_status = set_status.clone();
        move |_| {
            let auth_ctx = auth_ctx.clone();
            let set_status = set_status.clone();
            spawn_local(async move {
                match handle_oauth_callback().await {
                    Ok((access_token, refresh_token, expires_in, server_url)) => {
                        info!("OAuth callback successful");

                        // Save auth state
                        set_auth_state(
                            auth_ctx.set_auth,
                            access_token,
                            refresh_token,
                            expires_in,
                            server_url,
                        );

                        // Clean up temporary storage
                        if let Some(storage) =
                            window().and_then(|w| w.local_storage().ok().flatten())
                        {
                            let _ = storage.remove_item(STORAGE_KEY_CODE_VERIFIER);
                            let _ = storage.remove_item(STORAGE_KEY_CLIENT_ID);
                        }

                        // Redirect to home using window.location
                        if let Some(window) = window() {
                            let _ = window.location().set_pathname("/");
                        }
                    }
                    Err(e) => {
                        error!("OAuth callback failed: {}", e);
                        set_status.set(format!("Login failed: {}", e));

                        // Redirect to login after 3 seconds
                        set_timeout(
                            move || {
                                if let Some(window) = window() {
                                    let _ = window.location().set_pathname("/login");
                                }
                            },
                            std::time::Duration::from_secs(3),
                        );
                    }
                }
            });
        }
    });

    view! {
        <div class="callback-container">
            <div class="callback-card">
                <h2>"Authentication"</h2>
                <p>{move || status.get()}</p>
            </div>
        </div>
    }
}

/// Handle OAuth callback and exchange code for tokens
async fn handle_oauth_callback() -> Result<(String, String, u64, String), String> {
    info!("Handling OAuth callback");

    // Parse callback parameters
    let (code, error) = auth::parse_callback_params()?;

    if let Some(error) = error {
        return Err(format!("OAuth error: {}", error));
    }

    // Retrieve saved data from localStorage
    let storage = window()
        .and_then(|w| w.local_storage().ok().flatten())
        .ok_or("localStorage not available")?;

    let code_verifier = storage
        .get_item(STORAGE_KEY_CODE_VERIFIER)
        .ok()
        .flatten()
        .ok_or("Code verifier not found")?;

    let client_id = storage
        .get_item(STORAGE_KEY_CLIENT_ID)
        .ok()
        .flatten()
        .ok_or("Client ID not found")?;

    let server_url = storage::load_server_url().ok_or("Server URL not found")?;

    // Discover OAuth config again to get token endpoint
    let config = auth::discover_oauth_config(&server_url).await?;

    let redirect_uri = auth::get_redirect_uri()?;

    // Exchange authorization code for tokens
    let token_response = auth::exchange_code_for_tokens(
        &config.token_endpoint,
        &code,
        &code_verifier,
        &redirect_uri,
        &client_id,
    )
    .await?;

    Ok((
        token_response.access_token,
        token_response.refresh_token,
        token_response.expires_in,
        server_url,
    ))
}
