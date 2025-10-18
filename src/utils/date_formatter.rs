/// Format ISO timestamp to human-readable format
/// Examples:
/// - "Just now" (< 1 min)
/// - "5 minutes ago"
/// - "2 hours ago"
/// - "Yesterday at 3:45 PM"
/// - "Jan 15 at 2:30 PM"
/// - "Jan 15, 2024"
pub fn format_relative_time(iso_timestamp: &str) -> String {
    // For now, return a simple formatted date
    // TODO: Implement proper relative time formatting
    if iso_timestamp.len() >= 19 {
        // Parse YYYY-MM-DDTHH:MM:SS format
        let date_part = &iso_timestamp[..10]; // YYYY-MM-DD
        let time_part = &iso_timestamp[11..16]; // HH:MM

        // Format as "Jan 15 at 2:30 PM" style
        if let Some((year_month_day, _)) = date_part.split_once('T') {
            return format!("{} at {}", year_month_day, time_part);
        }

        // Simple fallback
        return format!("{} {}", date_part, time_part);
    }

    iso_timestamp.to_string()
}

/// Format ISO timestamp to full date
/// Example: "January 15, 2024 at 2:30 PM"
pub fn format_full_date(iso_timestamp: &str) -> String {
    if iso_timestamp.len() >= 19 {
        let date_part = &iso_timestamp[..10];
        let time_part = &iso_timestamp[11..16];
        format!("{} at {}", date_part, time_part)
    } else {
        iso_timestamp.to_string()
    }
}
