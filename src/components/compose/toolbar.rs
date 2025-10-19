use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use web_sys::window;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = document, js_name = execCommand)]
    fn exec_command(command: &str) -> bool;
}

/// Execute a formatting command on the contenteditable area
fn execute_command(command: &str, _value: Option<&str>) {
    if let Some(window) = window() {
        if let Some(document) = window.document() {
            // Use wasm-bindgen to call the deprecated but still functional execCommand
            use wasm_bindgen::JsCast;
            let _ = js_sys::Reflect::get(&document, &"execCommand".into())
                .ok()
                .and_then(|func| {
                    let func: js_sys::Function = func.dyn_into().ok()?;
                    func.call1(&document, &command.into()).ok()
                });
        }
    }
}

/// Toolbar for text formatting in the email editor
#[component]
pub fn Toolbar() -> impl IntoView {
    let on_bold = move |_| execute_command("bold", None);
    let on_italic = move |_| execute_command("italic", None);
    let on_underline = move |_| execute_command("underline", None);
    let on_bullet_list = move |_| execute_command("insertUnorderedList", None);
    let on_numbered_list = move |_| execute_command("insertOrderedList", None);
    let on_align_left = move |_| execute_command("justifyLeft", None);
    let on_align_center = move |_| execute_command("justifyCenter", None);
    let on_align_right = move |_| execute_command("justifyRight", None);
    let on_undo = move |_| execute_command("undo", None);
    let on_redo = move |_| execute_command("redo", None);

    view! {
        <div class="compose-toolbar">
            <div class="toolbar-group">
                <button
                    type="button"
                    class="toolbar-button"
                    on:click=on_bold
                    title="Bold (Ctrl+B)"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M15.6 10.79c.97-.67 1.65-1.77 1.65-2.79 0-2.26-1.75-4-4-4H7v14h7.04c2.09 0 3.71-1.7 3.71-3.79 0-1.52-.86-2.82-2.15-3.42zM10 6.5h3c.83 0 1.5.67 1.5 1.5s-.67 1.5-1.5 1.5h-3v-3zm3.5 9H10v-3h3.5c.83 0 1.5.67 1.5 1.5s-.67 1.5-1.5 1.5z"></path>
                    </svg>
                </button>
                <button
                    type="button"
                    class="toolbar-button"
                    on:click=on_italic
                    title="Italic (Ctrl+I)"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M10 4v3h2.21l-3.42 8H6v3h8v-3h-2.21l3.42-8H18V4z"></path>
                    </svg>
                </button>
                <button
                    type="button"
                    class="toolbar-button"
                    on:click=on_underline
                    title="Underline (Ctrl+U)"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M12 17c3.31 0 6-2.69 6-6V3h-2.5v8c0 1.93-1.57 3.5-3.5 3.5S8.5 12.93 8.5 11V3H6v8c0 3.31 2.69 6 6 6zm-7 2v2h14v-2H5z"></path>
                    </svg>
                </button>
            </div>

            <div class="toolbar-separator"></div>

            <div class="toolbar-group">
                <button
                    type="button"
                    class="toolbar-button"
                    on:click=on_bullet_list
                    title="Bullet list"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M4 10.5c-.83 0-1.5.67-1.5 1.5s.67 1.5 1.5 1.5 1.5-.67 1.5-1.5-.67-1.5-1.5-1.5zm0-6c-.83 0-1.5.67-1.5 1.5S3.17 7.5 4 7.5 5.5 6.83 5.5 6 4.83 4.5 4 4.5zm0 12c-.83 0-1.5.68-1.5 1.5s.68 1.5 1.5 1.5 1.5-.68 1.5-1.5-.67-1.5-1.5-1.5zM7 19h14v-2H7v2zm0-6h14v-2H7v2zm0-8v2h14V5H7z"></path>
                    </svg>
                </button>
                <button
                    type="button"
                    class="toolbar-button"
                    on:click=on_numbered_list
                    title="Numbered list"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M2 17h2v.5H3v1h1v.5H2v1h3v-4H2v1zm1-9h1V4H2v1h1v3zm-1 3h1.8L2 13.1v.9h3v-1H3.2L5 10.9V10H2v1zm5-6v2h14V5H7zm0 14h14v-2H7v2zm0-6h14v-2H7v2z"></path>
                    </svg>
                </button>
            </div>

            <div class="toolbar-separator"></div>

            <div class="toolbar-group">
                <button
                    type="button"
                    class="toolbar-button"
                    on:click=on_align_left
                    title="Align left"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M15 15H3v2h12v-2zm0-8H3v2h12V7zM3 13h18v-2H3v2zm0 8h18v-2H3v2zM3 3v2h18V3H3z"></path>
                    </svg>
                </button>
                <button
                    type="button"
                    class="toolbar-button"
                    on:click=on_align_center
                    title="Align center"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M7 15v2h10v-2H7zm-4 6h18v-2H3v2zm0-8h18v-2H3v2zm4-6v2h10V7H7zM3 3v2h18V3H3z"></path>
                    </svg>
                </button>
                <button
                    type="button"
                    class="toolbar-button"
                    on:click=on_align_right
                    title="Align right"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M3 21h18v-2H3v2zm6-4h12v-2H9v2zm-6-4h18v-2H3v2zm6-4h12V7H9v2zM3 3v2h18V3H3z"></path>
                    </svg>
                </button>
            </div>

            <div class="toolbar-separator"></div>

            <div class="toolbar-group">
                <button
                    type="button"
                    class="toolbar-button"
                    on:click=on_undo
                    title="Undo (Ctrl+Z)"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M12.5 8c-2.65 0-5.05.99-6.9 2.6L2 7v9h9l-3.62-3.62c1.39-1.16 3.16-1.88 5.12-1.88 3.54 0 6.55 2.31 7.6 5.5l2.37-.78C21.08 11.03 17.15 8 12.5 8z"></path>
                    </svg>
                </button>
                <button
                    type="button"
                    class="toolbar-button"
                    on:click=on_redo
                    title="Redo (Ctrl+Y)"
                >
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
                        <path d="M18.4 10.6C16.55 8.99 14.15 8 11.5 8c-4.65 0-8.58 3.03-9.96 7.22L3.9 16c1.05-3.19 4.05-5.5 7.6-5.5 1.95 0 3.73.72 5.12 1.88L13 16h9V7l-3.6 3.6z"></path>
                    </svg>
                </button>
            </div>
        </div>
    }
}
