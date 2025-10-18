/// Simple HTML sanitizer for email content
/// Removes dangerous tags and attributes to prevent XSS attacks
pub fn sanitize_html(html: &str) -> String {
    let mut sanitized = html.to_string();

    // Remove script tags and content
    sanitized = remove_tags(&sanitized, "script");
    sanitized = remove_tags(&sanitized, "iframe");
    sanitized = remove_tags(&sanitized, "object");
    sanitized = remove_tags(&sanitized, "embed");
    sanitized = remove_tags(&sanitized, "applet");

    // Remove event handlers (onclick, onload, etc.)
    sanitized = remove_event_handlers(&sanitized);

    // Remove javascript: URLs
    sanitized = sanitized.replace("javascript:", "");
    sanitized = sanitized.replace("data:text/html", "");

    sanitized
}

/// Remove all instances of a tag (including content)
fn remove_tags(html: &str, tag: &str) -> String {
    let open_tag = format!("<{}", tag);
    let close_tag = format!("</{}>", tag);

    let mut result = html.to_string();

    while let Some(start_pos) = result.to_lowercase().find(&open_tag.to_lowercase()) {
        if let Some(end_pos) = result[start_pos..]
            .to_lowercase()
            .find(&close_tag.to_lowercase())
        {
            let absolute_end = start_pos + end_pos + close_tag.len();
            result.replace_range(start_pos..absolute_end, "");
        } else {
            // No closing tag found, remove from start to end of string
            result.truncate(start_pos);
            break;
        }
    }

    result
}

/// Remove event handler attributes
fn remove_event_handlers(html: &str) -> String {
    let event_handlers = [
        "onclick",
        "ondblclick",
        "onmousedown",
        "onmouseup",
        "onmouseover",
        "onmousemove",
        "onmouseout",
        "onload",
        "onunload",
        "onchange",
        "onsubmit",
        "onreset",
        "onselect",
        "onblur",
        "onfocus",
        "onkeydown",
        "onkeypress",
        "onkeyup",
        "onerror",
        "onabort",
    ];

    let mut result = html.to_string();

    for handler in &event_handlers {
        // Remove handler="..." (with double quotes)
        result = remove_attribute(&result, handler);
    }

    result
}

/// Remove an attribute from HTML
fn remove_attribute(html: &str, attr: &str) -> String {
    let mut result = html.to_string();
    let pattern_double = format!(r#"{}=""#, attr);
    let pattern_single = format!(r#"{}='"#, attr);

    // Remove attr="value" patterns
    while let Some(start) = result.to_lowercase().find(&pattern_double.to_lowercase()) {
        if let Some(end) = result[start..].find('"') {
            let closing = result[start + end + 1..].find('"');
            if let Some(close_pos) = closing {
                result.replace_range(start..start + end + close_pos + 2, "");
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // Remove attr='value' patterns
    while let Some(start) = result.to_lowercase().find(&pattern_single.to_lowercase()) {
        if let Some(end) = result[start..].find('\'') {
            let closing = result[start + end + 1..].find('\'');
            if let Some(close_pos) = closing {
                result.replace_range(start..start + end + close_pos + 2, "");
            } else {
                break;
            }
        } else {
            break;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_script_tags() {
        let html = r#"<div>Hello <script>alert('xss')</script> World</div>"#;
        let result = sanitize_html(html);
        assert!(!result.contains("script"));
        assert!(result.contains("Hello"));
        assert!(result.contains("World"));
    }

    #[test]
    fn test_remove_event_handlers() {
        let html = r##"<a href="#" onclick="alert(xss)">Click</a>"##;
        let result = sanitize_html(html);
        assert!(!result.contains("onclick"));
    }
}
