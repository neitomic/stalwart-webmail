# Thread Detail View Implementation Plan

## Overview
Implement detailed thread view showing full email content and conversation history when user clicks on a thread.

## Current State
- Thread list view: ✓ Working
- Click handler in EmailListItem: ✓ Ready (logs thread ID)
- Email content not yet fetched from server

## Design Approach

### Layout (Gmail-style)
```
+------------------+-----------------------------------+
| Thread List      | Thread Detail View                |
| (left panel)     | +-------------------------------+ |
|                  | | Header (subject, actions)     | |
|                  | +-------------------------------+ |
|                  | | Email 1 (collapsed/expanded)  | |
|                  | | Email 2 (collapsed/expanded)  | |
|                  | | Email 3 (expanded - latest)   | |
|                  | +-------------------------------+ |
+------------------+-----------------------------------+
```

### State Management
Add to EmailContext:
- `selected_thread_id: Signal<Option<String>>`
- `selected_thread_emails: Signal<Vec<EmailFull>>` - Full email content
- `load_thread_detail(thread_id)` - Fetch full email bodies

### JMAP API Extension
Need to fetch full email content (not just preview):
- `Email/get` with properties: `bodyStructure`, `bodyValues`, `htmlBody`, `textBody`
- Parse MIME structure for display
- Handle attachments list

## Implementation Steps

### 1. Update JMAP Models
**Add to `src/models/jmap.rs`:**
```rust
// Full email with body content
pub struct EmailFull {
    pub id: String,
    pub thread_id: Option<String>,
    pub from: Vec<EmailAddress>,
    pub to: Vec<EmailAddress>,
    pub cc: Vec<EmailAddress>,
    pub bcc: Vec<EmailAddress>,
    pub subject: Option<String>,
    pub received_at: Option<String>,
    pub body_text: Option<String>,
    pub body_html: Option<String>,
    pub attachments: Vec<Attachment>,
}

pub struct Attachment {
    pub id: String,
    pub name: String,
    pub content_type: String,
    pub size: u64,
}
```

### 2. Update JMAP Service
**Add to `src/services/jmap.rs`:**
```rust
pub async fn get_email_full(
    session: &JmapSession,
    access_token: &str,
    email_id: &str,
) -> Result<EmailFull, JmapError>

pub async fn get_thread_emails_full(
    session: &JmapSession,
    access_token: &str,
    thread_id: &str,
) -> Result<Vec<EmailFull>, JmapError>
```

### 3. Update Email Context
**Add to `src/contexts/email_context.rs`:**
```rust
pub selected_thread_id: Signal<Option<String>>,
set_selected_thread_id: WriteSignal<Option<String>>,
pub selected_thread_emails: Signal<Vec<EmailFull>>,
set_selected_thread_emails: WriteSignal<Vec<EmailFull>>,

pub async fn select_thread(self, thread_id: String, access_token: String)
pub async fn close_thread_detail(self)
```

### 4. Create Thread Detail Component
**New file: `src/components/dashboard/thread_detail.rs`**

Components:
- `ThreadDetail` - Main container
- `ThreadHeader` - Subject, action buttons
- `EmailMessage` - Single email in thread (collapsible)
- `EmailHeader` - Sender, timestamp, to/cc
- `EmailBody` - HTML/text content display
- `AttachmentList` - Show attachments

Features:
- Collapse/expand individual emails
- Latest email expanded by default
- Reply/Forward buttons (TODO for later)
- Sanitize HTML content for safety
- Format timestamps (relative: "2 hours ago")

### 5. Update Dashboard Layout
**Modify `src/components/dashboard/layout.rs`:**
- Split into two-panel layout when thread is selected
- EmailList takes 40% width when detail view is open
- ThreadDetail takes 60% width
- Show/hide based on `selected_thread_id`

### 6. Update EmailListItem
**Modify `src/components/dashboard/email_list_item.rs`:**
```rust
let on_click = move |_| {
    let email_ctx = use_email_context();
    let auth = use_auth();
    if let Some(access_token) = auth.access_token.get() {
        spawn_local(async move {
            email_ctx.select_thread(thread_id.clone(), access_token).await;
        });
    }
};
```

### 7. HTML Sanitization
For security, sanitize HTML email content:
- Strip `<script>` tags
- Strip event handlers (onclick, onload, etc.)
- Convert relative URLs to absolute
- Sandbox iframes
- Use `DOMPurify` equivalent or simple regex-based sanitizer

### 8. Timestamp Formatting
Format timestamps in human-readable form:
- "Just now" (< 1 min)
- "5 minutes ago"
- "2 hours ago"
- "Yesterday at 3:45 PM"
- "Jan 15 at 2:30 PM"
- "Jan 15, 2024"

## Files to Create/Modify

**New:**
- `src/components/dashboard/thread_detail.rs`
- `src/components/dashboard/email_message.rs`
- `src/utils/mod.rs`
- `src/utils/html_sanitizer.rs`
- `src/utils/date_formatter.rs`

**Modify:**
- `src/models/jmap.rs` - Add EmailFull, Attachment
- `src/services/jmap.rs` - Add get_email_full, get_thread_emails_full
- `src/contexts/email_context.rs` - Add selected thread state
- `src/components/dashboard/layout.rs` - Two-panel layout
- `src/components/dashboard/email_list_item.rs` - Handle click
- `src/components/dashboard/mod.rs` - Export new components
- `public/styles.scss` - Thread detail styles

## Optional Enhancements (Later)
- Keyboard navigation (j/k, enter, esc)
- Mark as read when viewing
- Star/unstar from detail view
- Print thread
- Download attachments
- Inline image display

## Testing Strategy
1. Click on thread in list
2. Verify detail view opens
3. Verify all emails in thread are displayed
4. Verify HTML content renders safely
5. Test collapse/expand
6. Test close detail view
7. Test switching between threads
8. Test with threads containing attachments
