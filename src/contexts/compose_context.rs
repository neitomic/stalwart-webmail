use crate::models::jmap::EmailFull;
use leptos::prelude::*;

/// Compose mode (new email, reply, or reply all)
#[derive(Debug, Clone)]
pub enum ComposeMode {
    New,
    Reply(EmailFull),
    ReplyAll(EmailFull),
    Draft(EmailFull), // Editing an existing draft
}

/// Reply headers for email threading
#[derive(Debug, Clone, Default)]
pub struct ReplyHeaders {
    pub in_reply_to: Option<String>,
    pub references: Option<Vec<String>>,
}

/// Global compose state
#[derive(Debug, Clone, Copy)]
pub struct ComposeContext {
    pub is_open: RwSignal<bool>,
    pub mode: RwSignal<Option<ComposeMode>>,
    pub is_minimized: RwSignal<bool>,
    pub draft_id: RwSignal<Option<String>>, // Track current draft ID for deletion after send
    pub reply_headers: RwSignal<Option<ReplyHeaders>>, // Track reply threading headers
}

impl ComposeContext {
    pub fn new() -> Self {
        Self {
            is_open: RwSignal::new(false),
            mode: RwSignal::new(None),
            is_minimized: RwSignal::new(false),
            draft_id: RwSignal::new(None),
            reply_headers: RwSignal::new(None),
        }
    }

    /// Open compose modal with specified mode
    pub fn open(&self, mode: ComposeMode) {
        // Check mode type before moving
        let is_draft = matches!(mode, ComposeMode::Draft(_));

        self.mode.set(Some(mode));
        self.is_open.set(true);
        self.is_minimized.set(false);

        // Clear draft_id when opening new compose (except for Draft mode)
        if !is_draft {
            self.draft_id.set(None);
        }
    }

    /// Close compose modal
    pub fn close(&self) {
        self.is_open.set(false);
        self.mode.set(None);
        self.is_minimized.set(false);
        self.draft_id.set(None);
        self.reply_headers.set(None);
    }

    /// Toggle minimize state
    pub fn toggle_minimize(&self) {
        self.is_minimized.update(|v| *v = !*v);
    }
}

impl Default for ComposeContext {
    fn default() -> Self {
        Self::new()
    }
}
