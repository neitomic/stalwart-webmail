use crate::contexts::auth_context::use_auth;
use crate::models::jmap::{EmailFull, Identity, JmapSession, Mailbox, ThreadWithEmails};
use crate::services::jmap;
use leptos::prelude::*;
use leptos::task::spawn_local;
use log::{error, info};

/// Email context for managing email state
#[derive(Clone, Copy)]
pub struct EmailContext {
    pub session: Signal<Option<JmapSession>>,
    set_session: WriteSignal<Option<JmapSession>>,
    pub mailboxes: Signal<Vec<Mailbox>>,
    set_mailboxes: WriteSignal<Vec<Mailbox>>,
    pub identities: Signal<Vec<Identity>>,
    set_identities: WriteSignal<Vec<Identity>>,
    pub current_mailbox_id: Signal<Option<String>>,
    set_current_mailbox_id: WriteSignal<Option<String>>,
    pub threads: Signal<Vec<ThreadWithEmails>>,
    set_threads: WriteSignal<Vec<ThreadWithEmails>>,
    pub loading: Signal<bool>,
    set_loading: WriteSignal<bool>,
    pub error: Signal<Option<String>>,
    set_error: WriteSignal<Option<String>>,
    // Selected thread for detail view
    pub selected_thread_id: Signal<Option<String>>,
    pub(crate) set_selected_thread_id: WriteSignal<Option<String>>,
    pub selected_thread_emails: Signal<Vec<EmailFull>>,
    pub(crate) set_selected_thread_emails: WriteSignal<Vec<EmailFull>>,
    pub loading_thread: Signal<bool>,
    set_loading_thread: WriteSignal<bool>,
}

impl EmailContext {
    /// Initialize JMAP session
    pub async fn initialize_session(self, server_url: String, access_token: String) {
        self.set_loading.set(true);
        self.set_error.set(None);

        match jmap::get_session(&server_url, &access_token).await {
            Ok(session) => {
                info!("JMAP session initialized: {:?}", session);
                self.set_session.set(Some(session.clone()));

                // Load identities
                self.load_identities(access_token.clone()).await;

                // Load mailboxes after session is ready
                self.load_mailboxes(access_token.clone()).await;
            }
            Err(err) => {
                error!("Failed to initialize JMAP session: {}", err);
                self.set_error.set(Some(err.to_string()));
                self.set_loading.set(false);
            }
        }
    }

    /// Load user identities
    pub async fn load_identities(self, access_token: String) {
        let Some(session) = self.session.get() else {
            error!("Cannot load identities: no session");
            return;
        };

        match jmap::get_identities(&session, &access_token).await {
            Ok(identities) => {
                info!("Loaded {} identities", identities.len());
                self.set_identities.set(identities);
            }
            Err(err) => {
                error!("Failed to load identities: {}", err);
            }
        }
    }

    /// Load all mailboxes
    pub async fn load_mailboxes(self, access_token: String) {
        let Some(session) = self.session.get() else {
            error!("Cannot load mailboxes: no session");
            return;
        };

        match jmap::get_mailboxes(&session, &access_token).await {
            Ok(mut mailboxes) => {
                info!("Loaded {} mailboxes", mailboxes.len());

                // Sort by sortOrder
                mailboxes.sort_by_key(|m| m.sort_order);

                self.set_mailboxes.set(mailboxes.clone());

                // Set current mailbox to Inbox (or first mailbox)
                let inbox = mailboxes
                    .iter()
                    .find(|m| m.role.as_deref() == Some("inbox"))
                    .or_else(|| mailboxes.first());

                if let Some(inbox) = inbox {
                    self.set_current_mailbox_id.set(Some(inbox.id.clone()));
                    // Load threads for inbox
                    self.load_threads(inbox.id.clone(), access_token).await;
                } else {
                    self.set_loading.set(false);
                }
            }
            Err(err) => {
                error!("Failed to load mailboxes: {}", err);
                self.set_error.set(Some(err.to_string()));
                self.set_loading.set(false);
            }
        }
    }

    /// Load threads for a mailbox
    pub async fn load_threads(self, mailbox_id: String, access_token: String) {
        self.set_loading.set(true);
        self.set_error.set(None);
        self.set_current_mailbox_id.set(Some(mailbox_id.clone()));

        let Some(session) = self.session.get() else {
            error!("Cannot load threads: no session");
            self.set_loading.set(false);
            return;
        };

        match jmap::get_threads_for_mailbox(&session, &access_token, &mailbox_id, 50).await {
            Ok(threads) => {
                info!(
                    "Loaded {} threads for mailbox {}",
                    threads.len(),
                    mailbox_id
                );
                self.set_threads.set(threads);
                self.set_loading.set(false);
            }
            Err(err) => {
                error!("Failed to load threads: {}", err);
                self.set_error.set(Some(err.to_string()));
                self.set_loading.set(false);
            }
        }
    }

    /// Refresh current mailbox
    pub async fn refresh(self, access_token: String) {
        if let Some(mailbox_id) = self.current_mailbox_id.get() {
            self.load_threads(mailbox_id, access_token).await;
        }
    }

    /// Switch to a different mailbox
    pub async fn switch_mailbox(self, mailbox_id: String, access_token: String) {
        // Clear detail view when switching mailboxes
        self.set_selected_thread_id.set(None);
        self.set_selected_thread_emails.set(vec![]);

        self.load_threads(mailbox_id, access_token).await;
    }

    /// Select a thread and load full email content
    pub async fn select_thread(self, thread_id: String, access_token: String) {
        self.set_loading_thread.set(true);
        self.set_selected_thread_id.set(Some(thread_id.clone()));

        let Some(session) = self.session.get() else {
            error!("Cannot load thread: no session");
            self.set_loading_thread.set(false);
            return;
        };

        match jmap::get_thread_emails_full(&session, &access_token, &thread_id).await {
            Ok(emails) => {
                info!("Loaded {} emails for thread {}", emails.len(), thread_id);

                // Collect email IDs that are unread
                let unread_email_ids: Vec<String> = emails
                    .iter()
                    .filter(|e| !e.keywords.get("$seen").unwrap_or(&false))
                    .map(|e| e.id.clone())
                    .collect();

                // Mark unread emails as read
                if !unread_email_ids.is_empty() {
                    info!("Marking {} emails as read", unread_email_ids.len());
                    let session_clone = session.clone();
                    let access_token_clone = access_token.clone();
                    spawn_local(async move {
                        if let Err(err) = jmap::mark_emails_as_read(
                            &session_clone,
                            &access_token_clone,
                            unread_email_ids,
                        )
                        .await
                        {
                            error!("Failed to mark emails as read: {}", err);
                        }
                    });
                }

                self.set_selected_thread_emails.set(emails);
                self.set_loading_thread.set(false);
            }
            Err(err) => {
                error!("Failed to load thread emails: {}", err);
                self.set_error.set(Some(err.to_string()));
                self.set_loading_thread.set(false);
            }
        }
    }

    /// Close thread detail view and refresh thread list
    pub async fn close_thread_detail(self, access_token: String) {
        self.set_selected_thread_id.set(None);
        self.set_selected_thread_emails.set(Vec::new());

        // Refresh the thread list to update unread counts
        if let Some(mailbox_id) = self.current_mailbox_id.get() {
            self.load_threads(mailbox_id, access_token).await;
        }
    }
}

/// Provide email context at app root
pub fn provide_email_context() {
    let (session, set_session) = signal(None);
    let (mailboxes, set_mailboxes) = signal(Vec::new());
    let (identities, set_identities) = signal(Vec::new());
    let (current_mailbox_id, set_current_mailbox_id) = signal(None);
    let (threads, set_threads) = signal(Vec::new());
    let (loading, set_loading) = signal(false);
    let (error, set_error) = signal(None);
    let (selected_thread_id, set_selected_thread_id) = signal(None);
    let (selected_thread_emails, set_selected_thread_emails) = signal(Vec::new());
    let (loading_thread, set_loading_thread) = signal(false);

    let context = EmailContext {
        session: session.into(),
        set_session,
        mailboxes: mailboxes.into(),
        set_mailboxes,
        identities: identities.into(),
        set_identities,
        current_mailbox_id: current_mailbox_id.into(),
        set_current_mailbox_id,
        threads: threads.into(),
        set_threads,
        loading: loading.into(),
        set_loading,
        error: error.into(),
        set_error,
        selected_thread_id: selected_thread_id.into(),
        set_selected_thread_id,
        selected_thread_emails: selected_thread_emails.into(),
        set_selected_thread_emails,
        loading_thread: loading_thread.into(),
        set_loading_thread,
    };

    provide_context(context);

    // Initialize session when auth is ready
    let auth = use_auth();

    Effect::new(move || {
        if auth.is_authenticated.get() {
            let server_url = auth.server_url.get();
            let access_token = auth.access_token.get();

            if let (Some(server), Some(token)) = (server_url, access_token) {
                info!("Auth ready, initializing email context");
                spawn_local(async move {
                    context.initialize_session(server, token).await;
                });
            }
        }
    });
}

/// Use email context in components
pub fn use_email_context() -> EmailContext {
    use_context::<EmailContext>().expect("EmailContext not provided")
}
