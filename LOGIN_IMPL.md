# Login & Session Management Implementation Plan

## Architecture Overview

### OAuth Flow (Auto Client Registration)
1. User clicks "Login with Stalwart"
2. Discover OAuth endpoints from `/.well-known/oauth-authorization-server`
3. Auto-register client if needed (dynamic client registration)
4. Redirect to authorization endpoint with PKCE
5. Handle callback with authorization code
6. Exchange code for access/refresh tokens
7. Store tokens persistently in localStorage

### Components Structure

```
src/
├── pages/
│   ├── login.rs          # Login page with OAuth initiation
│   └── callback.rs       # OAuth callback handler
├── services/
│   ├── auth.rs           # OAuth logic, token exchange
│   └── storage.rs        # Token storage (localStorage)
└── contexts/
    └── auth_context.rs   # Global auth state (user, tokens, logout)
```

### State Management

**AuthContext (Global):**
- `user: Option<UserInfo>` - Current user data
- `access_token: Option<String>` - JWT access token
- `refresh_token: Option<String>` - Refresh token
- `is_authenticated: bool` - Auth status
- `logout()` - Clear session
- `refresh_session()` - Refresh tokens

**Storage Strategy:**
- LocalStorage for persistent tokens (survives tab close)
- Memory cache for active session
- Auto-restore session on app load
- Clear only on explicit logout or token expiry

### Security

- PKCE (Proof Key for Code Exchange) for OAuth
- State parameter for CSRF protection
- Token validation (check expiry, signature if needed)
- Automatic token refresh on expiry
- Clear tokens on logout

### Route Protection

```rust
<Route path=path!("/") view=move || {
    match is_authenticated.get() {
        true => view! { <MailList /> },
        false => view! { <Navigate path="/login" /> }
    }
} />
```

## Implementation Steps

1. **AuthContext** - Global state with signals, restore session on init
2. **Storage Service** - localStorage wrapper (save/load/clear tokens)
3. **Auth Service** - OAuth discovery, PKCE, token exchange
4. **Login Page** - Server URL input + "Login" button
5. **Callback Page** - Handle OAuth redirect, persist tokens
6. **Route Guards** - Protect authenticated routes
7. **Auto Refresh** - Background token renewal before expiry
8. **Session Restore** - Load tokens from localStorage on app start

## Configuration

User provides Stalwart server URL (e.g., `https://mail.spinpi.com`)
OAuth endpoints auto-discovered from well-known endpoint.

## Session Lifecycle

**App Start:**
1. Load tokens from localStorage
2. Validate token expiry
3. If valid → restore session
4. If expired → attempt refresh with refresh_token
5. If refresh fails → redirect to login

**User Closes Tab:**
- Tokens remain in localStorage
- Session persists

**Session Expiry:**
- Access token expires → auto-refresh in background
- Refresh token expires → clear storage, redirect to login

**Explicit Logout:**
- Clear all tokens from localStorage
- Clear memory cache
- Redirect to login

## Open Questions

1. **Server URL storage** - Yes, store in localStorage
2. **Token refresh timing** - Refresh 5min before expiry
3. **Error handling** - Show errors inline for now
4. **Multi-account** - Not in v1, design for single account
