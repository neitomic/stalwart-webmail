use crate::services::storage;
use leptos::prelude::*;
use log::error;

#[component]
pub fn ServerConfig(
    /// Callback when user submits configuration and wants to proceed with login
    #[prop(into)]
    on_submit: Callback<(String, Option<storage::ClientConfig>)>,
    /// Whether the component should be disabled (e.g., during loading)
    #[prop(default = false)]
    disabled: bool,
    /// Optional error message to display
    #[prop(default = None)]
    error_msg: Option<String>,
) -> impl IntoView {
    let (server_url, set_server_url) = signal(String::new());
    let (show_settings, set_show_settings) = signal(false);
    let (show_advanced, set_show_advanced) = signal(false);
    let (use_manual_client, set_use_manual_client) = signal(false);
    let (client_id, set_client_id) = signal(String::new());
    let (client_secret, set_client_secret) = signal(String::new());
    let (has_saved_config, set_has_saved_config) = signal(false);

    // Load saved configuration on mount
    Effect::new(move |_| {
        if let Some(saved_url) = storage::load_server_url() {
            set_server_url.set(saved_url);
            set_has_saved_config.set(true);
        }
        if let Some(config) = storage::load_client_config() {
            set_use_manual_client.set(true);
            set_client_id.set(config.client_id);
            if let Some(secret) = config.client_secret {
                set_client_secret.set(secret);
            }
        }
    });

    // Auto-save configuration to localStorage whenever it changes
    Effect::new(move |_| {
        let url = server_url.get();
        if !url.is_empty() && has_saved_config.get() {
            // Only auto-save if we already have a config (don't save on first load)
            if let Err(e) = storage::save_server_url(&url) {
                error!("Failed to save server URL: {}", e);
            }
        }
    });

    Effect::new(move |_| {
        if use_manual_client.get() {
            let id = client_id.get();
            let secret = client_secret.get();
            if !id.trim().is_empty() {
                let config = storage::ClientConfig {
                    client_id: id.trim().to_string(),
                    client_secret: if secret.trim().is_empty() {
                        None
                    } else {
                        Some(secret.trim().to_string())
                    },
                };
                if let Err(e) = storage::save_client_config(&config) {
                    error!("Failed to save client config: {}", e);
                }
            }
        } else {
            storage::clear_client_config();
        }
    });

    let handle_submit = move |_| {
        let url = server_url.get().trim().to_string();

        // Validate and prepare client config
        let manual_config = if use_manual_client.get() {
            let id = client_id.get().trim().to_string();
            if id.is_empty() {
                return; // Parent component should handle validation error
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

            Some(config)
        } else {
            None
        };

        // Save server URL
        if let Err(e) = storage::save_server_url(&url) {
            error!("Failed to save server URL: {}", e);
        }

        set_has_saved_config.set(true);
        set_show_settings.set(false);

        // Notify parent component to initiate OAuth
        on_submit.run((url, manual_config));
    };

    view! {
        <div class="server-config">
            {move || error_msg.clone().map(|msg| view! {
                <div class="error-message">
                    {msg}
                </div>
            })}

            {move || {
                let has_config = has_saved_config.get();
                let show_form = !has_config || show_settings.get();

                if show_form {
                    // Show full configuration form
                    view! {
                        <div class="config-form">
                            <div class="form-group">
                                <label for="server-url">"Server URL"</label>
                                <input
                                    type="text"
                                    id="server-url"
                                    placeholder="https://mail.example.com"
                                    value=move || server_url.get()
                                    on:input=move |ev| set_server_url.set(event_target_value(&ev))
                                    disabled=disabled
                                />
                            </div>

                            <div class="advanced-toggle">
                                <button
                                    type="button"
                                    class="link-button"
                                    on:click=move |_| set_show_advanced.set(!show_advanced.get())
                                    disabled=disabled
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
                                                disabled=disabled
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
                                                    disabled=disabled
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
                                                    disabled=disabled
                                                />
                                            </div>
                                        </>
                                    })}
                                </div>
                            })}

                            {move || {
                                if !has_config {
                                    // First-time configuration - show Continue button
                                    view! {
                                        <div class="config-actions">
                                            <button
                                                type="button"
                                                class="button-primary config-continue-button"
                                                on:click=handle_submit
                                                disabled=disabled
                                            >
                                                "Continue"
                                            </button>
                                        </div>
                                    }.into_any()
                                } else {
                                    // Editing existing config - no buttons needed, just close settings
                                    view! {}.into_any()
                                }
                            }}
                        </div>
                    }.into_any()
                } else {
                    // Show compact saved configuration view
                    view! {
                        <div class="config-saved">
                            <div class="server-info">
                                <span class="server-label">"Server:"</span>
                                <span class="server-url">{move || server_url.get()}</span>
                            </div>
                            <button
                                type="button"
                                class="settings-button"
                                on:click=move |_| set_show_settings.set(true)
                                disabled=disabled
                                title="Change server configuration"
                            >
                                "⚙"
                            </button>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
