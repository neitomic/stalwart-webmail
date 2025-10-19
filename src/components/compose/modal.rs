use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::ev;
use crate::components::compose::{Editor, Toolbar, RecipientInput};
use crate::components::compose::recipient_input::parse_recipients;
use crate::contexts::compose_context::{ComposeContext, ComposeMode};
use crate::contexts::auth_context::AuthContext;
use crate::contexts::email_context::use_email_context;
use crate::services::jmap::send_email;
use crate::models::jmap::EmailAddress;

/// Main compose modal component
#[component]
pub fn ComposeModal() -> impl IntoView {
    let compose_ctx = expect_context::<ComposeContext>();
    let auth_ctx = expect_context::<AuthContext>();

    // Form state
    let to = RwSignal::new(String::new());
    let cc = RwSignal::new(String::new());
    let bcc = RwSignal::new(String::new());
    let subject = RwSignal::new(String::new());
    let body = RwSignal::new(String::new());

    // UI state
    let show_cc = RwSignal::new(false);
    let show_bcc = RwSignal::new(false);
    let is_sending = RwSignal::new(false);
    let error_msg = RwSignal::new(None::<String>);

    // Initialize form based on compose mode
    Effect::new(move |_| {
        if let Some(mode) = compose_ctx.mode.get() {
            match mode {
                ComposeMode::New => {
                    // Clear all fields for new email
                    to.set(String::new());
                    cc.set(String::new());
                    bcc.set(String::new());
                    subject.set(String::new());
                    body.set(String::new());
                    show_cc.set(false);
                    show_bcc.set(false);
                }
                ComposeMode::Reply(email) => {
                    // Set reply-to from original sender
                    if let Some(from) = email.from.first() {
                        to.set(from.email.clone());
                    }
                    cc.set(String::new());
                    bcc.set(String::new());
                    show_cc.set(false);
                    show_bcc.set(false);

                    // Set subject with "Re: " prefix
                    let subj = email.subject.clone().unwrap_or_default();
                    if !subj.starts_with("Re: ") {
                        subject.set(format!("Re: {}", subj));
                    } else {
                        subject.set(subj);
                    }

                    // Set quoted body
                    let original_body = email.get_html_body()
                        .or_else(|| email.get_text_body())
                        .unwrap_or_default();
                    let sender = email.from.first()
                        .map(|a| a.name.clone().unwrap_or_else(|| a.email.clone()))
                        .unwrap_or_else(|| "Unknown".to_string());
                    body.set(format!(
                        "<br><br><blockquote style=\"margin-left: 0.8em; padding-left: 0.8em; border-left: 2px solid #ccc;\">On {}, {} wrote:<br>{}</blockquote>",
                        email.received_at.clone().unwrap_or_default(),
                        sender,
                        original_body
                    ));
                }
                ComposeMode::ReplyAll(email) => {
                    // Set reply-to from original sender
                    if let Some(from) = email.from.first() {
                        to.set(from.email.clone());
                    }

                    // Add all original recipients to CC, excluding self
                    let mut cc_list: Vec<String> = Vec::new();
                    for addr in &email.to {
                        if Some(&addr.email) != email.from.first().map(|f| &f.email) {
                            cc_list.push(addr.email.clone());
                        }
                    }
                    for addr in &email.cc {
                        cc_list.push(addr.email.clone());
                    }
                    if !cc_list.is_empty() {
                        cc.set(cc_list.join(", "));
                        show_cc.set(true);
                    } else {
                        cc.set(String::new());
                        show_cc.set(false);
                    }

                    bcc.set(String::new());
                    show_bcc.set(false);

                    // Set subject with "Re: " prefix
                    let subj = email.subject.clone().unwrap_or_default();
                    if !subj.starts_with("Re: ") {
                        subject.set(format!("Re: {}", subj));
                    } else {
                        subject.set(subj);
                    }

                    // Set quoted body
                    let original_body = email.get_html_body()
                        .or_else(|| email.get_text_body())
                        .unwrap_or_default();
                    let sender = email.from.first()
                        .map(|a| a.name.clone().unwrap_or_else(|| a.email.clone()))
                        .unwrap_or_else(|| "Unknown".to_string());
                    body.set(format!(
                        "<br><br><blockquote style=\"margin-left: 0.8em; padding-left: 0.8em; border-left: 2px solid #ccc;\">On {}, {} wrote:<br>{}</blockquote>",
                        email.received_at.clone().unwrap_or_default(),
                        sender,
                        original_body
                    ));
                }
            }
        }
    });

    // Wrap handlers in StoredValue so they can be called multiple times
    let on_close = StoredValue::new(move |_| {
        let has_content = !to.get().is_empty()
            || !subject.get().is_empty()
            || !body.get().trim().is_empty();

        if has_content {
            if let Some(window) = web_sys::window() {
                if window.confirm_with_message("Discard this draft?").unwrap_or(false) {
                    compose_ctx.close();
                    error_msg.set(None);
                }
            }
        } else {
            compose_ctx.close();
            error_msg.set(None);
        }
    });

    // Toggle minimize
    let on_minimize = StoredValue::new(move |_| {
        compose_ctx.toggle_minimize();
    });

    // Show Cc field
    let on_show_cc = StoredValue::new(move |_| {
        show_cc.set(true);
    });

    // Show Bcc field
    let on_show_bcc = StoredValue::new(move |_| {
        show_bcc.set(true);
    });

    // Handle send
    let on_send = StoredValue::new(move |_| {
        // Clear previous errors
        error_msg.set(None);

        // Validate recipients
        let to_list = match parse_recipients(&to.get()) {
            Ok(list) => list,
            Err(e) => {
                error_msg.set(Some(e));
                return;
            }
        };

        let cc_str = cc.get();
        let cc_list = if !cc_str.trim().is_empty() {
            match parse_recipients(&cc_str) {
                Ok(list) => list,
                Err(e) => {
                    error_msg.set(Some(e));
                    return;
                }
            }
        } else {
            vec![]
        };

        let bcc_str = bcc.get();
        let bcc_list = if !bcc_str.trim().is_empty() {
            match parse_recipients(&bcc_str) {
                Ok(list) => list,
                Err(e) => {
                    error_msg.set(Some(e));
                    return;
                }
            }
        } else {
            vec![]
        };

        // Warn if subject is empty
        let subj = subject.get();
        if subj.trim().is_empty() {
            if let Some(window) = web_sys::window() {
                if !window.confirm_with_message("Send this message without a subject?").unwrap_or(false) {
                    return;
                }
            }
        }

        // Get auth info
        let email_ctx = use_email_context();
        let session = match email_ctx.session.get() {
            Some(s) => s,
            None => {
                error_msg.set(Some("Not authenticated".to_string()));
                return;
            }
        };

        let access_token = match auth_ctx.access_token.get() {
            Some(t) => t,
            None => {
                error_msg.set(Some("No access token".to_string()));
                return;
            }
        };

        is_sending.set(true);

        // Convert to EmailAddress structs
        let to_addrs: Vec<EmailAddress> = to_list.into_iter().map(|email| EmailAddress {
            name: None,
            email,
        }).collect();

        let cc_addrs: Vec<EmailAddress> = cc_list.into_iter().map(|email| EmailAddress {
            name: None,
            email,
        }).collect();

        let bcc_addrs: Vec<EmailAddress> = bcc_list.into_iter().map(|email| EmailAddress {
            name: None,
            email,
        }).collect();

        let body_html = body.get();
        let subject_val = if subj.trim().is_empty() {
            "(No subject)".to_string()
        } else {
            subj
        };

        // Send email
        let compose_ctx_clone = compose_ctx.clone();
        spawn_local(async move {
            match send_email(
                &session,
                &access_token,
                to_addrs,
                cc_addrs,
                bcc_addrs,
                subject_val,
                body_html,
            ).await {
                Ok(_) => {
                    log::info!("Email sent successfully");
                    is_sending.set(false);
                    compose_ctx_clone.close();
                }
                Err(e) => {
                    log::error!("Failed to send email: {}", e);
                    error_msg.set(Some(format!("Failed to send: {}", e.message)));
                    is_sending.set(false);
                }
            }
        });
    });

    view! {
        <Show when=move || compose_ctx.is_open.get()>
            <div class="compose-modal-backdrop">
                <div class="compose-modal" class:minimized=move || compose_ctx.is_minimized.get()>
                    <div class="compose-header">
                        <span class="compose-title">
                            {move || match compose_ctx.mode.get() {
                                Some(ComposeMode::New) => "New Message",
                                Some(ComposeMode::Reply(_)) => "Reply",
                                Some(ComposeMode::ReplyAll(_)) => "Reply All",
                                None => "Compose",
                            }}
                        </span>
                        <div class="compose-header-actions">
                            <button
                                type="button"
                                class="compose-header-button"
                                on:click=move |ev| on_minimize.with_value(|f| f(ev))
                                title="Minimize"
                            >
                                <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor">
                                    <path d="M19 13H5v-2h14v2z"></path>
                                </svg>
                            </button>
                            <button
                                type="button"
                                class="compose-header-button"
                                on:click=move |ev| on_close.with_value(|f| f(ev))
                                title="Close"
                            >
                                <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor">
                                    <path d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z"></path>
                                </svg>
                            </button>
                        </div>
                    </div>

                    <Show when=move || !compose_ctx.is_minimized.get()>
                        <div class="compose-body">
                            <div class="compose-recipients">
                                <RecipientInput
                                    label="To:"
                                    value=to
                                    placeholder="Recipients"
                                />

                                <Show when=move || !show_cc.get() || !show_bcc.get()>
                                    <div class="compose-cc-bcc-buttons">
                                        <Show when=move || !show_cc.get()>
                                            <button
                                                type="button"
                                                class="compose-show-button"
                                                on:click=move |ev| on_show_cc.with_value(|f| f(ev))
                                            >
                                                "Cc"
                                            </button>
                                        </Show>
                                        <Show when=move || !show_bcc.get()>
                                            <button
                                                type="button"
                                                class="compose-show-button"
                                                on:click=move |ev| on_show_bcc.with_value(|f| f(ev))
                                            >
                                                "Bcc"
                                            </button>
                                        </Show>
                                    </div>
                                </Show>

                                <RecipientInput
                                    label="Cc:"
                                    value=cc
                                    show=show_cc.read_only()
                                    placeholder="Carbon copy"
                                />

                                <RecipientInput
                                    label="Bcc:"
                                    value=bcc
                                    show=show_bcc.read_only()
                                    placeholder="Blind carbon copy"
                                />

                                <div class="recipient-input">
                                    <label>"Subject:"</label>
                                    <input
                                        type="text"
                                        prop:value=move || subject.get()
                                        on:input=move |ev| {
                                            let val = event_target_value(&ev);
                                            subject.set(val);
                                        }
                                        placeholder="Subject"
                                    />
                                </div>
                            </div>

                            <Toolbar />

                            <Editor content=body />

                            <Show when=move || error_msg.get().is_some()>
                                <div class="compose-error">
                                    {move || error_msg.get().unwrap_or_default()}
                                </div>
                            </Show>

                            <div class="compose-footer">
                                <button
                                    type="button"
                                    class="compose-send-button"
                                    on:click=move |ev| on_send.with_value(|f| f(ev))
                                    disabled=move || is_sending.get()
                                >
                                    {move || if is_sending.get() { "Sending..." } else { "Send" }}
                                </button>
                            </div>
                        </div>
                    </Show>
                </div>
            </div>
        </Show>
    }
}
