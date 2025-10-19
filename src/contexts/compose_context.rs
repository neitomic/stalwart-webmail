use leptos::prelude::*;
use crate::models::jmap::EmailFull;

/// Compose mode (new email, reply, or reply all)
#[derive(Debug, Clone)]
pub enum ComposeMode {
    New,
    Reply(EmailFull),
    ReplyAll(EmailFull),
}

/// Global compose state
#[derive(Debug, Clone, Copy)]
pub struct ComposeContext {
    pub is_open: RwSignal<bool>,
    pub mode: RwSignal<Option<ComposeMode>>,
    pub is_minimized: RwSignal<bool>,
}

impl ComposeContext {
    pub fn new() -> Self {
        Self {
            is_open: RwSignal::new(false),
            mode: RwSignal::new(None),
            is_minimized: RwSignal::new(false),
        }
    }

    /// Open compose modal with specified mode
    pub fn open(&self, mode: ComposeMode) {
        self.mode.set(Some(mode));
        self.is_open.set(true);
        self.is_minimized.set(false);
    }

    /// Close compose modal
    pub fn close(&self) {
        self.is_open.set(false);
        self.mode.set(None);
        self.is_minimized.set(false);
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
