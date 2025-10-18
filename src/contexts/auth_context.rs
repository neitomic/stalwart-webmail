use crate::services::storage::{self, TokenData};
use leptos::prelude::*;
use log::info;

#[derive(Debug, Clone)]
pub struct AuthContext {
    pub is_authenticated: Signal<bool>,
    pub access_token: Signal<Option<String>>,
    pub server_url: Signal<Option<String>>,
    pub set_auth: WriteSignal<Option<AuthState>>,
    pub logout: Callback<()>,
}

#[derive(Debug, Clone)]
pub struct AuthState {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
    pub server_url: String,
}

/// Initialize auth context and restore session from localStorage
pub fn provide_auth_context() {
    let (auth_state, set_auth_state) = signal::<Option<AuthState>>(None);

    // Restore session from localStorage on init
    Effect::new(move |_| {
        if let Some(tokens) = storage::load_tokens() {
            if let Some(server_url) = storage::load_server_url() {
                let now = js_sys::Date::now() as i64 / 1000;
                if tokens.expires_at > now {
                    info!("Restoring session from localStorage");
                    set_auth_state.set(Some(AuthState {
                        access_token: tokens.access_token,
                        refresh_token: tokens.refresh_token,
                        expires_at: tokens.expires_at,
                        server_url,
                    }));
                } else {
                    info!("Session expired, clearing storage");
                    storage::clear_all();
                }
            }
        }
    });

    // Derived signals
    let is_authenticated = Signal::derive(move || auth_state.get().is_some());
    let access_token =
        Signal::derive(move || auth_state.get().map(|state| state.access_token.clone()));
    let server_url = Signal::derive(move || auth_state.get().map(|state| state.server_url.clone()));

    // Logout callback
    let logout = Callback::new(move |_| {
        info!("Logging out");
        set_auth_state.set(None);
        storage::clear_all();
    });

    let context = AuthContext {
        is_authenticated,
        access_token,
        server_url,
        set_auth: set_auth_state,
        logout,
    };

    provide_context(context);
}

/// Use auth context (must be called within a component that has AuthContext provided)
pub fn use_auth() -> AuthContext {
    use_context::<AuthContext>().expect("AuthContext not found")
}

/// Save authentication state to both context and localStorage
pub fn set_auth_state(
    set_auth: WriteSignal<Option<AuthState>>,
    access_token: String,
    refresh_token: String,
    expires_in: u64,
    server_url: String,
) {
    let now = js_sys::Date::now() as i64 / 1000;
    let expires_at = now + expires_in as i64;

    // Save to localStorage
    let token_data = TokenData {
        access_token: access_token.clone(),
        refresh_token: refresh_token.clone(),
        expires_at,
    };

    if let Err(e) = storage::save_tokens(&token_data) {
        log::error!("Failed to save tokens: {}", e);
    }

    if let Err(e) = storage::save_server_url(&server_url) {
        log::error!("Failed to save server URL: {}", e);
    }

    // Update context
    set_auth.set(Some(AuthState {
        access_token,
        refresh_token,
        expires_at,
        server_url,
    }));

    info!("Authentication state saved");
}
