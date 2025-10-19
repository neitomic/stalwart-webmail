use leptos::ev::Event;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;

/// Recipient input field with email validation
#[component]
pub fn RecipientInput(
    /// Label for the input (e.g., "To:", "Cc:", "Bcc:")
    label: &'static str,
    /// Signal containing the recipient string (comma-separated emails)
    value: RwSignal<String>,
    /// Whether to show the field (for Cc/Bcc toggle)
    #[prop(optional)]
    show: Option<ReadSignal<bool>>,
    /// Placeholder text
    #[prop(default = "")]
    placeholder: &'static str,
) -> impl IntoView {
    let on_input = move |ev: Event| {
        let target = ev
            .target()
            .and_then(|t| t.dyn_into::<HtmlInputElement>().ok());
        if let Some(input) = target {
            value.set(input.value());
        }
    };

    // If show signal is provided and false, don't render
    let should_show = move || show.map(|s| s.get()).unwrap_or(true);

    view! {
        <Show when=should_show>
            <div class="recipient-input">
                <label>{label}</label>
                <input
                    type="text"
                    prop:value=move || value.get()
                    on:input=on_input
                    placeholder=placeholder
                />
            </div>
        </Show>
    }
}

/// Validate email address format
pub fn is_valid_email(email: &str) -> bool {
    let email = email.trim();
    if email.is_empty() {
        return false;
    }

    // Simple email validation
    email.contains('@') && email.len() > 3 && {
        let parts: Vec<&str> = email.split('@').collect();
        parts.len() == 2 && !parts[0].is_empty() && !parts[1].is_empty() && parts[1].contains('.')
    }
}

/// Parse comma-separated email list and validate
pub fn parse_recipients(input: &str) -> Result<Vec<String>, String> {
    let recipients: Vec<String> = input
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if recipients.is_empty() {
        return Err("At least one recipient is required".to_string());
    }

    for recipient in &recipients {
        if !is_valid_email(recipient) {
            return Err(format!("Invalid email address: {}", recipient));
        }
    }

    Ok(recipients)
}
