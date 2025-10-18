# Email Threads View Implementation Plan

## Overview
Implement real email threads view using JMAP API (RFC 8620/8621) to fetch and display emails from Stalwart server.

## Current State
- OAuth authentication: ✓ Working
- Access token available in AuthContext
- Mock email data in EmailList component
- Gmail-style UI layout: ✓ Complete

## Implementation Steps

### 1. JMAP Client Service (`src/services/jmap.rs`)

**JMAP API Basics:**
- Endpoint: `{server_url}/jmap/`
- Method: POST
- Auth: `Authorization: Bearer {access_token}`
- Content-Type: `application/json`

**Core Methods:**
```rust
// Session discovery
pub async fn get_session(server_url: &str, access_token: &str) -> Result<JmapSession>

// Fetch mailboxes (Inbox, Sent, etc.)
pub async fn get_mailboxes(session: &JmapSession, account_id: &str) -> Result<Vec<Mailbox>>

// Fetch email threads
pub async fn get_threads(session: &JmapSession, account_id: &str, mailbox_id: &str) -> Result<Vec<Thread>>

// Fetch emails for threads
pub async fn get_emails(session: &JmapSession, account_id: &str, email_ids: Vec<String>) -> Result<Vec<Email>>
```

### 2. Data Models (`src/models/jmap.rs`)

```rust
// JMAP Session
pub struct JmapSession {
    pub api_url: String,
    pub account_id: String,
    pub primary_accounts: HashMap<String, String>,
}

// Mailbox (Inbox, Sent, etc.)
pub struct Mailbox {
    pub id: String,
    pub name: String,
    pub role: Option<String>, // "inbox", "sent", etc.
    pub total_emails: u32,
    pub unread_emails: u32,
}

// Thread
pub struct Thread {
    pub id: String,
    pub email_ids: Vec<String>,
}

// Email
pub struct Email {
    pub id: String,
    pub thread_id: String,
    pub mailbox_ids: Vec<String>,
    pub from: Vec<EmailAddress>,
    pub to: Vec<EmailAddress>,
    pub subject: String,
    pub preview: String,
    pub received_at: String,
    pub size: u64,
    pub keywords: HashMap<String, bool>, // "$seen", "$flagged", etc.
    pub has_attachment: bool,
}

pub struct EmailAddress {
    pub name: Option<String>,
    pub email: String,
}
```

### 3. Email Context (`src/contexts/email_context.rs`)

**Global State:**
```rust
pub struct EmailContext {
    pub session: Signal<Option<JmapSession>>,
    pub mailboxes: Signal<Vec<Mailbox>>,
    pub current_mailbox: Signal<Option<String>>,
    pub threads: Signal<Vec<ThreadWithEmails>>, // Thread + first email
    pub loading: Signal<bool>,
    pub error: Signal<Option<String>>,
}
```

**Actions:**
- `initialize_session()` - Get JMAP session on app load
- `load_mailboxes()` - Fetch all mailboxes
- `switch_mailbox(mailbox_id)` - Change current view
- `load_threads(mailbox_id)` - Fetch threads for mailbox
- `refresh()` - Reload current view

### 4. Update Components

**Sidebar (`src/components/dashboard/sidebar.rs`):**
- Replace hardcoded items with real mailboxes from context
- Show real unread counts
- Click handler → switch mailbox in context

**EmailList (`src/components/dashboard/email_list.rs`):**
- Remove mock data
- Subscribe to `threads` signal from context
- Display threads with most recent email preview
- Show loading state
- Show error state
- Refresh button → trigger context refresh

**EmailListItem (`src/components/dashboard/email_list_item.rs`):**
- Update to use real Email model
- Parse keywords for starred/unread state
- Format timestamp properly
- Extract sender name/email

### 5. Integration Flow

1. **App initialization** (in `src/lib.rs` or `src/pages/home.rs`):
   - Provide EmailContext
   - Initialize JMAP session with access_token + server_url from AuthContext

2. **Dashboard mount**:
   - EmailContext loads mailboxes
   - Sets current_mailbox to "inbox" (or first mailbox with role="inbox")
   - Loads threads for current mailbox

3. **Sidebar interaction**:
   - User clicks mailbox
   - Context switches current_mailbox
   - Context loads threads for new mailbox
   - EmailList reactively updates

4. **Refresh**:
   - User clicks refresh in EmailList
   - Context reloads threads for current mailbox
   - UI updates automatically

## Technical Notes

**JMAP Request Format:**
```json
{
  "using": ["urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail"],
  "methodCalls": [
    ["Email/query", {
      "accountId": "account123",
      "filter": { "inMailbox": "mailbox456" },
      "sort": [{ "property": "receivedAt", "isAscending": false }],
      "limit": 50
    }, "a"],
    ["Email/get", {
      "accountId": "account123",
      "#ids": { "resultOf": "a", "name": "Email/query", "path": "/ids" },
      "properties": ["id", "threadId", "from", "subject", "preview", "receivedAt", "keywords", "hasAttachment"]
    }, "b"]
  ]
}
```

**Thread Grouping:**
- JMAP server provides threadId for each email
- Group emails by threadId client-side
- Display most recent email as thread preview
- Show email count per thread

## Files to Create/Modify

**New:**
- `src/services/jmap.rs`
- `src/models/jmap.rs`
- `src/models/mod.rs`
- `src/contexts/email_context.rs`

**Modify:**
- `src/lib.rs` or `src/pages/home.rs` - Provide EmailContext
- `src/components/dashboard/sidebar.rs` - Use real mailboxes
- `src/components/dashboard/email_list.rs` - Use real threads
- `src/components/dashboard/email_list_item.rs` - Use real Email model
- `Cargo.toml` - Add chrono for date parsing (if needed)

## Dependencies

Check if needed:
- `chrono` - Date/time parsing and formatting
- Already have: `gloo-net`, `serde`, `serde_json`

## Testing Strategy

1. Verify JMAP session establishment
2. Verify mailbox fetch
3. Verify thread/email fetch for Inbox
4. Test switching between mailboxes
5. Test refresh functionality
6. Test loading/error states
7. Test with empty mailbox
8. Test with large mailbox (pagination later)
