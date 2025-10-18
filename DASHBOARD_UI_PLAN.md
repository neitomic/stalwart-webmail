# Gmail-Like Dashboard UI Plan

## Overview
Build home dashboard UI that mimics Gmail's interface for displaying emails after successful login.

## Layout Structure

### 1. Main Container
- Full viewport height layout
- Three main sections: header, sidebar, and content area

### 2. Header (Top Bar)
- Logo and app name (left)
- Search bar (center)
- User profile menu with logout (right)
- Height: ~64px, fixed position

### 3. Sidebar (Left Panel)
- Compose button (prominent, top)
- Navigation items:
  - Inbox (with unread count badge)
  - Starred
  - Snoozed
  - Sent
  - Drafts
  - Trash
  - Spam
- Width: ~256px, collapsible on mobile

### 4. Main Content Area
- Email list view (thread style)
- Each email row shows:
  - Checkbox for selection
  - Star icon (toggle)
  - Sender name
  - Subject line
  - Preview text
  - Timestamp
  - Attachment indicator (if present)
- Hover effects on rows
- Selected state styling

### 5. Action Bar
- Located above email list
- Bulk actions: select all, archive, delete, mark as read/unread
- Filter/sort controls
- Pagination controls

## Components to Create

### New Components
1. `DashboardLayout` - Main layout wrapper
2. `Header` - Top navigation bar
3. `Sidebar` - Left navigation panel
4. `EmailList` - Email thread list
5. `EmailListItem` - Single email row
6. `ComposeButton` - Prominent compose action
7. `SearchBar` - Email search input
8. `UserMenu` - Profile dropdown menu

### Component Hierarchy
```
Home
└── DashboardLayout
    ├── Header
    │   ├── SearchBar
    │   └── UserMenu
    ├── Sidebar
    │   └── ComposeButton
    └── EmailList
        └── EmailListItem (repeated)
```

## Styling Approach
- Use CSS Grid/Flexbox for layout
- Gmail color scheme: white/gray backgrounds, blue accents
- Responsive breakpoints for mobile/tablet/desktop
- Smooth transitions and hover states
- Add new styles to `public/styles.scss`

## Mock Data
- Create temporary mock email data for initial UI rendering
- Structure: sender, subject, preview, timestamp, starred, unread

## Implementation Steps
1. Create component files in `src/components/dashboard/`
2. Update `src/components/mod.rs` to export new components
3. Replace placeholder Home component with DashboardLayout
4. Add dashboard-specific styles to `styles.scss`
5. Test responsive behavior

## Notes
- Start with static mock data (no IMAP integration yet)
- Focus on UI/UX matching Gmail's aesthetic
- Ensure all interactive elements have proper hover/active states
- Keep components modular for future email data integration
