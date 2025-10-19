use leptos::prelude::*;
use leptos::ev::Event;
use web_sys::window;

/// Rich text editor component using contenteditable
#[component]
pub fn Editor(
    /// Signal containing the HTML content
    content: RwSignal<String>,
) -> impl IntoView {
    let editor_ref = NodeRef::<leptos::html::Div>::new();

    // Handle input changes
    let on_input = move |_ev: Event| {
        if let Some(editor) = editor_ref.get() {
            let html = editor.inner_html();
            content.set(html);
        }
    };

    // Set initial content when editor is mounted
    Effect::new(move |_| {
        if let Some(editor) = editor_ref.get() {
            let current_content = content.get();
            if editor.inner_html() != current_content {
                editor.set_inner_html(&current_content);
            }
        }
    });

    // Handle paste - for now, allow default paste behavior
    // TODO: Implement proper paste sanitization using clipboard API
    let on_paste = move |_ev: web_sys::ClipboardEvent| {
        // Allow default paste for now
    };

    view! {
        <div
            node_ref=editor_ref
            class="compose-editor"
            contenteditable="true"
            on:input=on_input
            on:paste=on_paste
            data-placeholder="Compose your message..."
        >
        </div>
    }
}
