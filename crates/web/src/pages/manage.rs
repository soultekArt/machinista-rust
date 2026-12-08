//! `/manage` (ticket 0060): the editor's sign-in and the Home content form, matching
//! `SPEC/html/manage.html`. The server renders the login state; the client checks the session and
//! shows the editor (the Dioxus 0.7 hydration limit, recorded in 0061).

use std::collections::HashMap;

use dioxus::prelude::*;
use shared::content::{FieldKind, ManageView};
use shared::site::{section_fields, Page, DEFAULT_PAGE, SECTIONS};

const LABEL: &str = "font-mono text-xs uppercase tracking-widest text-brut-muted";
const INPUT: &str = "w-full bg-brut-surface border-2 border-brut-border px-3 py-2 text-base text-brut-text focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary";
const TAG: &str = "font-mono text-[0.65rem] uppercase tracking-widest text-brut-muted border border-brut-border px-1.5 py-0.5";
const TAG_SAVED: &str = "font-mono text-[0.65rem] uppercase tracking-widest text-brut-primary border border-brut-primary px-1.5 py-0.5";
const RESET: &str = "inline-flex min-h-11 items-center font-mono text-xs uppercase tracking-widest text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary";
const PRIMARY: &str = "inline-flex min-h-11 items-center justify-center bg-brut-primary text-brut-canvas font-mono text-sm uppercase tracking-widest border-2 border-brut-primary px-6 py-2 hover:bg-transparent hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary focus-visible:transition-none transition-colors duration-150";

fn page_from_query(query: &str) -> Option<Page> {
    match query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("page="))
    {
        Some(key) => Page::from_key(key),
        None => Some(DEFAULT_PAGE),
    }
}

#[cfg(target_arch = "wasm32")]
fn selected_page() -> Option<Page> {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .and_then(|search| page_from_query(&search))
        .or(Some(DEFAULT_PAGE))
}

#[cfg(not(target_arch = "wasm32"))]
fn selected_page() -> Option<Page> {
    #[cfg(feature = "server")]
    {
        if let Some(ctx) = dioxus::fullstack::FullstackContext::current() {
            let query = ctx.parts_mut().uri.query().unwrap_or_default().to_string();
            return page_from_query(&query);
        }
    }
    Some(DEFAULT_PAGE)
}

#[cfg(target_arch = "wasm32")]
async fn load_state(page: Page) -> Option<ManageView> {
    gloo_net::http::Request::get(&format!("/manage/state?page={}", page.key()))
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()
}

#[cfg(not(target_arch = "wasm32"))]
async fn load_state(_page: Page) -> Option<ManageView> {
    None
}

/// The card the server rendered, read before the first client render so hydration agrees (0070).
#[cfg(target_arch = "wasm32")]
fn read_embedded_view() -> ManageView {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return ManageView::Login;
    };
    let Some(script) = document.get_element_by_id("manage-view-data") else {
        return ManageView::Login;
    };
    script
        .text_content()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(ManageView::Login)
}

#[cfg(feature = "server")]
fn initial_view() -> ManageView {
    let page = selected_page().unwrap_or(DEFAULT_PAGE);
    let headers = dioxus::fullstack::FullstackContext::current()
        .map(|ctx| ctx.parts_mut().headers.clone())
        .unwrap_or_default();
    crate::manage::setup::initial_view_for(&headers, page)
}

#[cfg(target_arch = "wasm32")]
fn initial_view() -> ManageView {
    read_embedded_view()
}

#[cfg(not(any(feature = "server", target_arch = "wasm32")))]
fn initial_view() -> ManageView {
    ManageView::Login
}

fn view_script(view: &ManageView) -> String {
    serde_json::to_string(view).unwrap_or_else(|_| "{\"state\":\"login\"}".to_string())
}

#[cfg(target_arch = "wasm32")]
async fn save_fields(page: Page, values: HashMap<String, String>) -> Result<(), String> {
    let body = serde_json::json!({ "page": page.key(), "values": values });
    let response = gloo_net::http::Request::post("/manage/content")
        .json(&body)
        .map_err(|err| err.to_string())?
        .send()
        .await
        .map_err(|err| err.to_string())?;
    if response.ok() {
        Ok(())
    } else {
        Err(format!("save refused ({})", response.status()))
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn save_fields(_page: Page, _values: HashMap<String, String>) -> Result<(), String> {
    Err("not in the browser".to_string())
}

#[cfg(target_arch = "wasm32")]
async fn reset_fields(page: Page, key: String) -> Result<(), String> {
    let body = serde_json::json!({ "page": page.key(), "key": key });
    let response = gloo_net::http::Request::post("/manage/content/reset")
        .json(&body)
        .map_err(|err| err.to_string())?
        .send()
        .await
        .map_err(|err| err.to_string())?;
    if response.ok() {
        Ok(())
    } else {
        Err(format!("reset refused ({})", response.status()))
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn reset_fields(_page: Page, _key: String) -> Result<(), String> {
    Err("not in the browser".to_string())
}

#[cfg(target_arch = "wasm32")]
async fn upload_image(page: Page, key: String, file: dioxus::html::FileData) -> Result<(), String> {
    let bytes = file.read_bytes().await.map_err(|err| err.to_string())?;
    let array = js_sys::Uint8Array::new_with_length(bytes.len() as u32);
    array.copy_from(&bytes);
    let parts = js_sys::Array::new();
    parts.push(&array);
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(
        file.content_type()
            .as_deref()
            .unwrap_or("application/octet-stream"),
    );
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options)
        .map_err(|_| "cannot read the file".to_string())?;
    let form = web_sys::FormData::new().map_err(|_| "cannot build the form".to_string())?;
    form.append_with_str("page", page.key()).ok();
    form.append_with_str("key", &key).ok();
    form.append_with_blob_and_filename("file", &blob, &file.name())
        .ok();
    let response = gloo_net::http::Request::post("/manage/media")
        .body(form)
        .map_err(|err| err.to_string())?
        .send()
        .await
        .map_err(|err| err.to_string())?;
    if response.ok() {
        Ok(())
    } else {
        Err(format!("upload refused ({})", response.status()))
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn upload_image(
    _page: Page,
    _key: String,
    _file: dioxus::html::FileData,
) -> Result<(), String> {
    Err("not in the browser".to_string())
}

/// Show the status, then reload so the Default/Saved tags and values match the store.
fn reload_soon() {
    #[cfg(target_arch = "wasm32")]
    spawn(async move {
        gloo_timers::future::TimeoutFuture::new(1200).await;
        if let Some(window) = web_sys::window() {
            let _ = window.location().reload();
        }
    });
}

/// 0088/0089: the Save button's state, shown on the design tokens. There is no sentence beside it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SaveState {
    Clean,
    Dirty,
    Saved,
}

impl SaveState {
    const fn as_str(self) -> &'static str {
        match self {
            SaveState::Clean => "clean",
            SaveState::Dirty => "dirty",
            SaveState::Saved => "saved",
        }
    }
}

/// A short result at the top of the editor (success) or in the panel's error line (failure).
#[derive(Clone, PartialEq, Eq, Debug)]
struct Toast {
    message: String,
    error: bool,
}

/// The Save button in all three states: grey, danger with white text, success with canvas text.
const SAVE_BUTTON: &str = "inline-flex min-h-11 w-full items-center justify-center font-mono text-sm uppercase tracking-widest border-2 px-6 py-2 focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150 md:w-auto data-[state=clean]:border-brut-border data-[state=clean]:bg-brut-surface data-[state=clean]:text-brut-muted data-[state=dirty]:border-brut-danger data-[state=dirty]:bg-brut-danger data-[state=dirty]:text-white data-[state=saved]:border-brut-success data-[state=saved]:bg-brut-success data-[state=saved]:text-brut-canvas";

/// 0089: dirty is "a field differs from what the page loaded, or an image is picked and not yet
/// uploaded". The saved state is not overwritten while its green is showing.
fn recompute_save_state(
    page: Page,
    initial: &HashMap<String, String>,
    pending: bool,
    mut save_state: Signal<SaveState>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        if *save_state.peek() == SaveState::Saved {
            return;
        }
        let dirty = pending
            || read_values(page)
                .iter()
                .any(|(key, value)| initial.get(key) != Some(value));
        save_state.set(if dirty {
            SaveState::Dirty
        } else {
            SaveState::Clean
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (page, initial, pending, &mut save_state);
    }
}

/// 0089: a toast hides itself after a few seconds.
fn show_toast(mut toast: Signal<Option<Toast>>, message: String, error: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        toast.set(Some(Toast {
            message: message.clone(),
            error,
        }));
        spawn(async move {
            gloo_timers::future::TimeoutFuture::new(3000).await;
            if toast
                .peek()
                .as_ref()
                .is_some_and(|current| current.message == message)
            {
                toast.set(None);
            }
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (&mut toast, message, error);
    }
}

/// 0093: the failure line is red text with no box; it fades out on the save button's 800ms clock
/// and then empties, while the button stays dirty.
fn show_error_line(mut line: Signal<Option<String>>, mut fading: Signal<bool>, message: String) {
    line.set(Some(message.clone()));
    fading.set(false);
    #[cfg(target_arch = "wasm32")]
    spawn(async move {
        gloo_timers::future::TimeoutFuture::new(800).await;
        if line.peek().clone().as_deref() == Some(message.as_str()) {
            fading.set(true);
            gloo_timers::future::TimeoutFuture::new(150).await;
            if line.peek().clone().as_deref() == Some(message.as_str()) {
                line.set(None);
                fading.set(false);
            }
        }
    });
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = &mut fading;
    }
}

#[component]
pub fn Manage(#[props(default)] view: Option<ManageView>) -> Element {
    let selected = selected_page();
    let invalid_page = selected.is_none();
    let page = selected.unwrap_or(DEFAULT_PAGE);
    let state = use_resource(move || async move { load_state(page).await });
    let mut status = use_signal(String::new);
    let error = use_signal(|| false);
    let setup_error = use_signal(|| false);

    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let mut error = error;
        let mut setup_error = setup_error;
        use_hook(move || {
            let window = web_sys::window();
            let search = window
                .as_ref()
                .and_then(|window| window.location().search().ok())
                .unwrap_or_default();
            error.set(search.contains("error=credentials") || search.contains("error=unavailable"));
            setup_error.set(search.contains("error=setup"));
            if let (Some(window), Some(document)) =
                (window, web_sys::window().and_then(|w| w.document()))
            {
                if let (Ok(path), Ok(search)) =
                    (window.location().pathname(), window.location().search())
                {
                    let next = format!("{path}{search}");
                    for id in [
                        "manage-signin-next",
                        "manage-signout-next",
                        "manage-setup-next",
                    ] {
                        if let Some(input) = document.get_element_by_id(id).and_then(|element| {
                            element.dyn_into::<web_sys::HtmlInputElement>().ok()
                        }) {
                            input.set_value(&next);
                        }
                    }
                }
            }
        });
    }

    let fallback = view.unwrap_or_else(initial_view);
    let current = state
        .value()
        .cloned()
        .flatten()
        .unwrap_or_else(|| fallback.clone());
    let json = view_script(&fallback);
    let is_editor = matches!(current, ManageView::Editor { .. });
    let is_setup = matches!(current, ManageView::Setup);
    let data = match &current {
        ManageView::Editor { data } => Some(data.clone()),
        _ => None,
    };
    let initial = data
        .as_ref()
        .map(|data| data.values.clone())
        .unwrap_or_default();
    #[cfg(target_arch = "wasm32")]
    let mut seeded_page = use_signal(|| None::<Page>);
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let current = state.value().cloned().flatten();
        if let Some(ManageView::Editor { data }) = current {
            if seeded_page() != Some(page) {
                seed_values(page, &data);
                seeded_page.set(Some(page));
            }
        }
    });
    let mut collapsed = use_signal(|| false);
    let mut save_state = use_signal(|| SaveState::Clean);
    let mut pending_upload = use_signal(|| false);
    let toast = use_signal(|| None::<Toast>);
    let mut error_line = use_signal(|| None::<String>);
    let mut error_fading = use_signal(|| false);
    let field_initial = initial.clone();
    #[cfg(target_arch = "wasm32")]
    {
        // 0077: the header shows the sign-out once this page is the editor.
        use_effect(move || {
            let view = state
                .value()
                .cloned()
                .flatten()
                .unwrap_or_else(|| fallback.clone());
            crate::layout::publish_manage_editor(matches!(view, ManageView::Editor { .. }));
        });
    }

    rsx! {
        script { id: "manage-view-data", r#type: "application/json", dangerous_inner_html: "{json}" }
        if is_editor {
            // 0082: the page path lives in the body, below the header; its page is the editor's h1.
            nav { id: "manage-breadcrumb", "aria-label": "Breadcrumb", class: "w-full py-2",
                ol { class: "flex flex-wrap items-center gap-2 font-mono text-xs uppercase tracking-widest text-brut-muted",
                    li {
                        h1 { id: "manage-title", class: "text-brut-text", "aria-current": "page", {page.label()} }
                    }
                }
            }
        }
        section {
            id: "manage-page",
            "data-proto": "manage.page",
            "data-state": if is_editor { "editor" } else if is_setup { "setup" } else { "login" },
            class: if is_editor {
                // 0091/0092: the editor's columns run down to the footer's line, so no bottom gap.
                "w-full flex-1 pt-10 md:pt-16 pb-0 flex flex-col gap-10"
            } else {
                "w-full flex-1 py-10 md:py-16 flex flex-col gap-10 justify-center"
            },
            if invalid_page {
                div { id: "manage-invalid-page", class: "w-full max-w-md mx-auto border-2 border-brut-border bg-brut-surface p-6 md:p-8",
                    h1 { id: "manage-title", class: "text-2xl", "Page not found" }
                    p { class: "mt-2 text-sm text-brut-muted", "That page is not registered in this application." }
                }
            } else if let Some(data) = &data {
                div { id: "manage-editor", "data-proto": "manage.editor", class: "flex flex-1 flex-col gap-6",
                    p {
                        id: "manage-toast",
                        role: if toast().is_some_and(|current| current.error) { "alert" } else { "status" },
                        "aria-live": if toast().is_some_and(|current| current.error) { "assertive" } else { "polite" },
                        "data-state": if toast().is_some_and(|current| current.error) { "error" } else { "success" },
                        hidden: toast().is_none(),
                        class: "w-full max-w-md border-2 px-4 py-3 text-sm data-[state=success]:border-brut-success data-[state=success]:bg-brut-success data-[state=success]:text-brut-canvas data-[state=error]:border-brut-danger data-[state=error]:bg-brut-danger data-[state=error]:text-brut-text",
                        {toast().map(|current| current.message).unwrap_or_default()}
                    }
                    div { class: "flex flex-1 flex-col gap-8 md:flex-row md:items-stretch md:gap-0",
                        // 0082: the page rail; a column at >=768, a row on phones, collapsible.
                        div {
                            id: "manage-pages-pane",
                            "data-collapsed": if collapsed() { "true" } else { "false" },
                            class: if collapsed() {
                                "group md:w-16 md:shrink-0 md:transition-[width] md:duration-150"
                            } else {
                                "group md:w-28 md:shrink-0 md:transition-[width] md:duration-150"
                            },
                            nav {
                                id: "manage-pages",
                                "data-proto": "manage.pages",
                                "aria-label": "Pages",
                                class: "flex flex-col gap-3 border-b border-brut-border pb-4 md:h-full md:border-b-0 md:border-r md:pb-0 md:pr-6",
                                div { class: "flex items-center justify-between gap-2",
                                    p { class: "{LABEL} group-data-[collapsed=true]:hidden", "Pages" }
                                    button {
                                        id: "manage-pages-toggle",
                                        r#type: "button",
                                        "aria-expanded": if collapsed() { "false" } else { "true" },
                                        "aria-controls": "manage-pages-list",
                                        title: "Show or hide the page menu",
                                        onclick: move |_| collapsed.toggle(),
                                        class: "inline-flex min-h-11 min-w-11 items-center justify-center text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150 md:-mr-3",
                                        svg {
                                            "aria-hidden": "true",
                                            view_box: "0 0 16 16",
                                            fill: "none",
                                            stroke: "currentColor",
                                            "stroke-width": "1.5",
                                            class: "h-4 w-4 transition-transform duration-150 group-data-[collapsed=true]:rotate-180",
                                            path { d: "M10 4l-4 4 4 4" }
                                        }
                                        span { class: "sr-only", "Pages" }
                                    }
                                }
                                ul {
                                    id: "manage-pages-list",
                                    hidden: collapsed(),
                                    class: "flex flex-row flex-wrap items-center gap-x-6 gap-y-2 md:flex-col md:items-start",
                                    for entry in Page::ALL {
                                        li {
                                            a {
                                                id: "manage-page-{entry.key()}",
                                                href: entry.href(),
                                                "aria-current": if entry == page { "page" } else { "false" },
                                                class: "inline-flex min-h-11 items-center border-b-2 border-brut-primary font-mono text-xs uppercase tracking-widest text-brut-primary hover:opacity-80 focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-opacity duration-150",
                                                {entry.label()}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    form {
                        id: "manage-form",
                        class: "flex min-w-0 flex-1 flex-col gap-6 md:border-r md:border-brut-border",
                        oninput: {
                            let initial = field_initial.clone();
                            move |_| {
                                recompute_save_state(
                                    page,
                                    &initial,
                                    *pending_upload.peek(),
                                    save_state,
                                )
                            }
                        },
                        onsubmit: move |event| {
                            event.prevent_default();
                            let changed: HashMap<String, String> = read_values(page)
                                .into_iter()
                                .filter(|(key, value)| initial.get(key) != Some(value))
                                .collect();
                            spawn(async move {
                                match save_fields(page, changed).await {
                                    Ok(()) => {
                                        status.set("Saved. The page shows the new values.".to_string());
                                        error_line.set(None);
                                        error_fading.set(false);
                                        save_state.set(SaveState::Saved);
                                        #[cfg(target_arch = "wasm32")]
                                        spawn(async move {
                                            gloo_timers::future::TimeoutFuture::new(800).await;
                                            if *save_state.peek() == SaveState::Saved {
                                                save_state.set(SaveState::Clean);
                                            }
                                        });
                                        reload_soon();
                                    }
                                    Err(err) => {
                                        status.set(format!("Not saved: {err}"));
                                        show_error_line(
                                            error_line,
                                            error_fading,
                                            format!("Not saved: {err}"),
                                        );
                                        save_state.set(SaveState::Dirty);
                                    }
                                }
                            });
                        },
                        for (index, section) in SECTIONS.iter().enumerate() {
                            details {
                                key: "{section.key}",
                                id: "manage-section-{section.key}",
                                open: index == 0,
                                class: "group border-t border-brut-border pt-4",
                                summary { class: "flex cursor-pointer list-none items-start justify-between gap-4 py-2 focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary md:pl-10 md:pr-10 [&::-webkit-details-marker]:hidden",
                                    span { class: "font-mono text-xs uppercase tracking-widest text-brut-text transition-colors duration-150 group-hover:text-brut-primary", {section.label} }
                                    svg {
                                        "aria-hidden": "true",
                                        view_box: "0 0 16 16",
                                        fill: "none",
                                        stroke: "currentColor",
                                        "stroke-width": "1.5",
                                        class: "mt-1 h-4 w-4 shrink-0 text-brut-muted transition-transform duration-150 group-hover:text-brut-primary group-open:rotate-180",
                                        path { d: "M4 6l4 4 4-4" }
                                    }
                                }
                                div { class: "grid grid-cols-1 gap-6 pt-4 pb-2 md:grid-cols-2 md:pl-10 md:pr-10",
                        for field in section_fields(page, *section) {
                            {
                                let slug = field.slug;
                                let value = data.values.get(field.key).cloned().unwrap_or_default();
                                let saved = data.saved.iter().any(|key| key == field.key);
                                let full = field.wide;
                                rsx! {
                                    div {
                                        key: "{field.key}",
                                        class: if full { "flex flex-col gap-2 md:col-span-2" } else { "flex flex-col gap-2" },
                                        div { class: "flex items-center justify-between gap-4",
                                            label { r#for: "manage-field-{slug}", class: LABEL, {field.label} }
                                            div { class: "flex items-center gap-3",
                                                span { class: if saved { TAG_SAVED } else { TAG }, if saved { "Saved" } else { "Default" } }
                                                button {
                                                    id: "manage-reset-{slug}",
                                                    r#type: "button",
                                                    class: RESET,
                                                    onclick: {
                                                        let key = field.key.to_string();
                                                        move |_| {
                                                            let key = key.clone();
                                                            spawn(async move {
                                                                match reset_fields(page, key).await {
                                                                    Ok(()) => {
                                                                        status.set("Reset. The page shows the default.".to_string());
                                                                        error_line.set(None);
                                                                        error_fading.set(false);
                                                                        pending_upload.set(false);
                                                                        save_state.set(SaveState::Clean);
                                                                        show_toast(
                                                                            toast,
                                                                            "Reset. The page shows the default.".to_string(),
                                                                            false,
                                                                        );
                                                                        reload_soon();
                                                                    }
                                                                    Err(err) => {
                                                                        status.set(format!("Not reset: {err}"));
                                                                        show_error_line(
                                                                            error_line,
                                                                            error_fading,
                                                                            format!("Not reset: {err}"),
                                                                        );
                                                                    }
                                                                }
                                                            });
                                                        }
                                                    },
                                                    "Reset"
                                                }
                                            }
                                        }
                                        if field.kind == FieldKind::Multiline {
                                            textarea {
                                                id: "manage-field-{slug}",
                                                rows: "3",
                                                class: "{INPUT} min-h-24 resize-y",
                                                initial_value: "{value}",
                                            }
                                        } else if field.kind.is_image() {
                                            div { class: "flex flex-col gap-3 md:flex-row md:items-start",
                                                img {
                                                    src: "{value}",
                                                    alt: "The current card artwork",
                                                    width: "827",
                                                    height: "1470",
                                                    class: "h-[171px] w-auto rounded-lg border-2 border-brut-border bg-brut-canvas",
                                                }
                                                div { class: "flex flex-col gap-2",
                                                    input {
                                                        id: "manage-field-{slug}",
                                                        r#type: "file",
                                                        accept: "image/png,image/jpeg,image/webp",
                                                        onchange: {
                                                            let key = field.key.to_string();
                                                            move |event: FormEvent| {
                                                                let Some(file) = event.files().into_iter().next() else { return };
                                                                // 0089: a picked image is a pending upload until it lands.
                                                                pending_upload.set(true);
                                                                save_state.set(SaveState::Dirty);
                                                                error_line.set(None);
                                                                error_fading.set(false);
                                                                let key = key.clone();
                                                                spawn(async move {
                                                                    match upload_image(page, key, file).await {
                                                                        Ok(()) => {
                                                                            pending_upload.set(false);
                                                                            status.set("Artwork uploaded. The page shows it after the reload.".to_string());
                                                                            save_state.set(SaveState::Clean);
                                                                            show_toast(
                                                                                toast,
                                                                                "Artwork uploaded. The page shows it after the reload.".to_string(),
                                                                                false,
                                                                            );
                                                                            reload_soon();
                                                                        }
                                                                        Err(err) => {
                                                                            status.set(format!("Not uploaded: {err}"));
                                                                            show_error_line(
                                                                                error_line,
                                                                                error_fading,
                                                                                format!("Not uploaded: {err}"),
                                                                            );
                                                                        }
                                                                    }
                                                                });
                                                            }
                                                        },
                                                        class: "block w-full text-sm text-brut-muted file:mr-4 file:min-h-11 file:cursor-pointer file:border-2 file:border-brut-border file:bg-brut-surface file:px-4 file:font-mono file:text-xs file:uppercase file:tracking-widest file:text-brut-text hover:file:border-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary",
                                                    }
                                                    p { class: "text-sm text-brut-muted", "PNG, JPEG or WebP, up to 5 MB. Upload wiring is next; the current artwork is above." }
                                                }
                                            }
        } else if let FieldKind::Background(options) = field.kind {
                                            div { class: "flex flex-col gap-3",
                                                select {
                                                    id: "manage-field-{slug}",
                                                    class: "{INPUT} bg-brut-canvas",
                                                    for option in options {
                                                        option {
                                                            value: "{option.value}",
                                                            selected: option.value == value.as_str(),
                                                            "{option.label}"
                                                        }
                                                    }
                                                }
                                                div { class: "flex flex-col gap-2",
                                                    input {
                                                        id: "manage-upload-{slug}",
                                                        r#type: "file",
                                                        accept: "image/png,image/jpeg,image/webp",
                                                        onchange: {
                                                            let key = field.key.to_string();
                                                            move |event: FormEvent| {
                                                                let Some(file) = event.files().into_iter().next() else { return };
                                                                pending_upload.set(true);
                                                                save_state.set(SaveState::Dirty);
                                                                error_line.set(None);
                                                                error_fading.set(false);
                                                                let key = key.clone();
                                                                spawn(async move {
                                                                    match upload_image(page, key.clone(), file).await {
                                                                        Ok(()) => {
                                                                            if let Err(err) = save_fields(page, HashMap::from([(key.clone(), "image".to_string())])).await {
                                                                                status.set(format!("Not saved: {err}"));
                                                                                show_error_line(error_line, error_fading, format!("Not saved: {err}"));
                                                                                return;
                                                                            }
                                                                            pending_upload.set(false);
                                                                            status.set("Background uploaded. The page shows it after the reload.".to_string());
                                                                            save_state.set(SaveState::Clean);
                                                                            show_toast(toast, "Background uploaded. The page shows it after the reload.".to_string(), false);
                                                                            reload_soon();
                                                                        }
                                                                        Err(err) => {
                                                                            status.set(format!("Not uploaded: {err}"));
                                                                            show_error_line(error_line, error_fading, format!("Not uploaded: {err}"));
                                                                        }
                                                                    }
                                                                });
                                                            }
                                                        },
                                                        class: "block w-full text-sm text-brut-muted file:mr-4 file:min-h-11 file:cursor-pointer file:border-2 file:border-brut-border file:bg-brut-surface file:px-4 file:font-mono file:text-xs file:uppercase file:tracking-widest file:text-brut-text hover:file:border-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary",
                                                    }
                                                    p { class: "text-sm text-brut-muted", "Used when the select says Image. PNG, JPEG or WebP, up to 5 MB." }
                                                }
                                            }
                                        } else {
                                            input {
                                                id: "manage-field-{slug}",
                                                r#type: match field.kind {
                                                    FieldKind::Url => "url",
                                                    FieldKind::Email => "email",
                                                    _ => "text",
                                                },
                                                class: INPUT,
                                                // Uncontrolled: a re-render (the dirty state) must not reset typing.
                                                initial_value: "{value}",
                                            }
                                        }
                                    }
                                }
                            }
                        }
                                }
                            }
                        }
                        // 0072: the closing panel is in flow; a sticky bar hid focused fields.
                        // 0095: it takes its own right inset, so the group rules reach the right rule.
                        div {
                            id: "manage-actions",
                            class: "flex flex-col gap-4 border-2 border-brut-border bg-brut-surface px-4 py-4 md:ml-10 md:mr-10 md:flex-row md:items-center md:justify-end",
                            // 0088/0093: failures get red text with no box, fading on the button's clock.
                            p {
                                id: "manage-error-line",
                                role: "alert",
                                hidden: error_line().is_none(),
                                class: if error_fading() {
                                    "w-full text-sm text-brut-danger transition-opacity duration-150 opacity-0 md:mr-auto md:w-auto"
                                } else {
                                    "w-full text-sm text-brut-danger transition-opacity duration-150 md:mr-auto md:w-auto"
                                },
                                {error_line().unwrap_or_default()}
                            }
                            // The sentence is gone; this keeps announcements for screen readers.
                            p { id: "manage-status", role: "status", "aria-live": "polite", class: "sr-only", {status()} }
                            button {
                                id: "manage-save",
                                r#type: "submit",
                                "data-state": save_state().as_str(),
                                class: SAVE_BUTTON,
                                "Save changes"
                            }
                        }
                    }
                    }
                }
            } else if is_setup {
                // First run (0069/0070, ADR 0008): one account, created here once.
                div { id: "manage-setup", "data-proto": "manage.setup", class: "w-full max-w-md mx-auto border-2 border-brut-border bg-brut-surface p-6 md:p-8",
                    h1 { id: "manage-title", class: "font-display text-2xl", "Create the editor account" }
                    p { class: "mt-2 text-sm text-brut-muted", "One account for the site; it is created here once." }
                    form { action: "/manage/setup", method: "post", class: "mt-6 flex flex-col gap-5",
                        input { id: "manage-setup-next", r#type: "hidden", name: "next", value: "/manage" }
                        div { class: "flex flex-col gap-2",
                            label { r#for: "manage-setup-email", class: LABEL, "Email" }
                            input { id: "manage-setup-email", name: "email", r#type: "email", required: true, autocomplete: "email", class: "{INPUT} bg-brut-canvas" }
                        }
                        div { class: "flex flex-col gap-2",
                            label { r#for: "manage-setup-password", class: LABEL, "Password" }
                            input { id: "manage-setup-password", name: "password", r#type: "password", required: true, minlength: "8", autocomplete: "new-password", class: "{INPUT} bg-brut-canvas" }
                        }
                        div { class: "flex flex-col gap-2",
                            label { r#for: "manage-setup-confirm", class: LABEL, "Confirm password" }
                            input { id: "manage-setup-confirm", name: "confirm", r#type: "password", required: true, minlength: "8", autocomplete: "new-password", class: "{INPUT} bg-brut-canvas" }
                        }
                        div { class: "min-h-20 md:min-h-[60px]",
                            p { id: "manage-setup-error", role: "alert", hidden: !setup_error(), class: "text-sm text-brut-text",
                                span { class: "mr-2 font-mono text-[0.65rem] uppercase tracking-widest text-brut-primary", "Error" }
                                "The account was not created. Check the fields and try again."
                            }
                        }
                        button { id: "manage-setup-submit", r#type: "submit", class: PRIMARY, "Create account" }
                    }
                }
            } else {
                // Logged out (0064): only the sign-in card, centred both ways under the header.
                div { id: "manage-login", "data-proto": "manage.login", class: "w-full max-w-md mx-auto border-2 border-brut-border bg-brut-surface p-6 md:p-8",
                    h1 { id: "manage-title", class: "text-2xl", "Sign in" }
                    form { action: "/manage/sign-in", method: "post", class: "mt-6 flex flex-col gap-5",
                        input { id: "manage-signin-next", r#type: "hidden", name: "next", value: "/manage" }
                        div { class: "flex flex-col gap-2",
                            label { r#for: "manage-email", class: LABEL, "Email" }
                            input { id: "manage-email", name: "email", r#type: "email", required: true, autocomplete: "username", class: "{INPUT} bg-brut-canvas" }
                        }
                        div { class: "flex flex-col gap-2",
                            label { r#for: "manage-password", class: LABEL, "Password" }
                            input { id: "manage-password", name: "password", r#type: "password", required: true, autocomplete: "current-password", class: "{INPUT} bg-brut-canvas" }
                        }
                        // 0071: the slot keeps the card's size when the error appears.
                        div { class: "min-h-[60px] md:min-h-10",
                            p { id: "manage-error", role: "alert", hidden: !error(), class: "text-sm text-brut-text",
                                span { class: "mr-2 font-mono text-[0.65rem] uppercase tracking-widest text-brut-primary", "Error" }
                                "That email and password do not match."
                            }
                        }
                        button { id: "manage-signin", r#type: "submit", class: PRIMARY, "Sign in" }
                    }
                }
            }
        }
    }
}

/// Hydration of an SSR editor: `initial_value` is applied when Dioxus creates the input on the
/// client, not when it hydrates server markup, so seed the DOM once when the editor data arrives.
#[cfg(target_arch = "wasm32")]
fn seed_values(page: Page, data: &shared::content::ManageData) {
    use wasm_bindgen::JsCast;

    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    for field in shared::site::fields(page) {
        if field.kind.is_image() {
            continue;
        }
        let Some(value) = data.values.get(field.key) else {
            continue;
        };
        let Some(element) = document.get_element_by_id(&format!("manage-field-{}", field.slug))
        else {
            continue;
        };
        if field.kind.background_options().is_some() {
            if let Ok(select) = element.dyn_into::<web_sys::HtmlSelectElement>() {
                select.set_value(value);
            }
        } else if field.kind == FieldKind::Multiline {
            if let Ok(input) = element.dyn_into::<web_sys::HtmlTextAreaElement>() {
                input.set_value(value);
            }
        } else if let Ok(input) = element.dyn_into::<web_sys::HtmlInputElement>() {
            input.set_value(value);
        }
    }
}

/// The input values on submit, read from the DOM by id (the subscribe form's pattern).
#[cfg(target_arch = "wasm32")]
fn read_values(page: Page) -> HashMap<String, String> {
    use wasm_bindgen::JsCast;

    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return HashMap::new();
    };
    let mut values = HashMap::new();
    for field in shared::site::fields(page) {
        if field.kind.is_image() {
            continue;
        }
        let slug = field.slug;
        let value = document
            .get_element_by_id(&format!("manage-field-{slug}"))
            .and_then(|element| {
                if field.kind == FieldKind::Multiline {
                    element
                        .dyn_into::<web_sys::HtmlTextAreaElement>()
                        .ok()
                        .map(|input| input.value())
                } else if field.kind.background_options().is_some() {
                    element
                        .dyn_into::<web_sys::HtmlSelectElement>()
                        .ok()
                        .map(|select| select.value())
                } else {
                    element
                        .dyn_into::<web_sys::HtmlInputElement>()
                        .ok()
                        .map(|input| input.value())
                }
            })
            .unwrap_or_default();
        values.insert(field.key.to_string(), value);
    }
    values
}

#[cfg(not(target_arch = "wasm32"))]
fn read_values(_page: Page) -> HashMap<String, String> {
    HashMap::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::content::{ManageData, ManageView};

    #[test]
    fn the_page_query_selects_a_registered_page_or_the_default() {
        assert_eq!(page_from_query("?page=home"), Some(Page::DEFAULT));
        assert_eq!(page_from_query(""), Some(Page::DEFAULT));
        assert_eq!(page_from_query("?page=nope"), None);
    }

    /// 0064/0065: a logged-out `/manage` is only the sign-in card, centred under the header, and the
    /// card's "Sign in" is the page's one `h1` carrying `#manage-title`.
    #[test]
    fn the_login_state_is_only_the_centred_card() {
        let html = dioxus_ssr::render_element(rsx! {
            Manage { view: Some(ManageView::Login) }
        });

        assert!(html.contains(r#"data-state="login""#), "{html}");
        assert!(html.contains("justify-center"), "{html}");
        assert_eq!(html.matches("<h1").count(), 1, "{html}");
        assert!(html.contains(r#"<h1 id="manage-title""#), "{html}");
        assert!(html.contains("Sign in"), "{html}");
        assert!(html.contains("mx-auto"), "{html}");
        // 0092: the cards keep their padding; only the editor sheds its bottom gap.
        assert!(html.contains("py-10 md:py-16"), "{html}");
        assert!(!html.contains("pb-0"), "{html}");

        // The intro belongs to the editor state only; the subtitle was removed (0069).
        assert!(!html.contains("Soultek · Content"), "{html}");
        assert!(
            !html.contains("The home page's words, artwork and links."),
            "{html}"
        );
        assert!(
            !html.contains("The editor account, not the public site."),
            "{html}"
        );
        // 0071: the error line's slot is laid out whether or not the error is shown.
        assert!(html.contains("min-h-[60px] md:min-h-10"), "{html}");
        assert!(html.contains(r#"id="manage-error""#), "{html}");
    }

    /// 0074/0075: both cards' error line is plain text — no red box — with the mono tan "Error"
    /// label, and the reserved slot from 0071 is still what keeps the card from resizing.
    #[test]
    fn the_error_lines_are_plain_text_with_an_error_label() {
        for (view, id, slot) in [
            (
                ManageView::Login,
                "manage-error",
                "min-h-[60px] md:min-h-10",
            ),
            (
                ManageView::Setup,
                "manage-setup-error",
                "min-h-20 md:min-h-[60px]",
            ),
        ] {
            let html = dioxus_ssr::render_element(rsx! { Manage { view: Some(view.clone()) } });

            assert!(!html.contains("border-brut-danger"), "{view:?}: {html}");
            assert!(html.contains(&format!(r#"id="{id}""#)), "{view:?}: {html}");
            assert!(html.contains(r#"role="alert""#), "{view:?}: {html}");
            assert!(html.contains(slot), "{view:?}: {html}");
            assert!(
                html.contains(
                    r#"<span class="mr-2 font-mono text-[0.65rem] uppercase tracking-widest text-brut-primary">Error</span>"#
                ),
                "{view:?}: {html}"
            );
        }
    }

    /// 0069/0070: with no editor account, `/manage` offers the one-account setup card.
    #[test]
    fn the_setup_state_is_the_create_account_card() {
        let html = dioxus_ssr::render_element(rsx! {
            Manage { view: Some(ManageView::Setup) }
        });

        assert!(html.contains(r#"data-state="setup""#), "{html}");
        assert!(html.contains(r#"data-proto="manage.setup""#), "{html}");
        assert_eq!(html.matches("<h1").count(), 1, "{html}");
        assert!(html.contains("Create the editor account"), "{html}");
        for id in [
            "manage-setup-email",
            "manage-setup-password",
            "manage-setup-confirm",
            "manage-setup-submit",
            "manage-setup-error",
        ] {
            assert!(html.contains(&format!(r#"id="{id}""#)), "{id}: {html}");
        }
        assert!(html.contains(r#"action="/manage/setup""#), "{html}");
        assert!(!html.contains(r#"id="manage-login""#), "{html}");
        assert!(html.contains("min-h-20 md:min-h-[60px]"), "{html}");
    }

    /// 0058/0070: a live session still renders the Home form from the fetched data.
    #[test]
    fn the_editor_state_renders_the_home_form_for_the_session() {
        let html = dioxus_ssr::render_element(rsx! {
            Manage {
                view: Some(ManageView::Editor {
                    data: ManageData {
                        email: "editor@example.test".to_string(),
                        values: HashMap::new(),
                        saved: Vec::new(),
                    },
                })
            }
        });

        assert!(html.contains(r#"data-state="editor""#), "{html}");
        assert!(html.contains(r#"id="manage-editor""#), "{html}");
        assert!(html.contains("editor@example.test"), "{html}");
        assert!(
            html.contains(r#"id="manage-field-overview-title""#),
            "{html}"
        );
    }

    /// 0082/0077: the editor renders the body breadcrumb, the slim rail with its toggle, and the
    /// registry's four collapsible groups.
    #[test]
    fn the_editor_renders_the_body_breadcrumb_and_the_rail() {
        let html = dioxus_ssr::render_element(rsx! {
            Manage {
                view: Some(ManageView::Editor {
                    data: ManageData {
                        email: "editor@example.test".to_string(),
                        values: HashMap::new(),
                        saved: Vec::new(),
                    },
                })
            }
        });

        // The breadcrumb is body content (the component renders no header), before the section,
        // and its page is the editor's one h1.
        let crumb = html
            .find(r#"id="manage-breadcrumb""#)
            .unwrap_or_else(|| panic!("no breadcrumb: {html}"));
        let section = html.find(r#"id="manage-page""#).unwrap();
        assert!(crumb < section, "breadcrumb is not before the page: {html}");
        assert!(html.contains(r#"aria-label="Breadcrumb""#), "{html}");
        assert!(!html.contains("<header"), "no header in the page: {html}");
        assert_eq!(html.matches("<h1").count(), 1, "{html}");
        assert!(html.contains(r#"<h1 id="manage-title""#), "{html}");
        // 0083/0084: one crumb only — the page being edited, no Soultek/Manage trail.
        let crumb_markup = &html[crumb..section];
        assert!(!crumb_markup.contains("Soultek"), "{crumb_markup}");
        assert!(!crumb_markup.contains("Manage"), "{crumb_markup}");
        assert!(crumb_markup.contains(">Dashboard</h1>"), "{crumb_markup}");

        // The rail: the manage.pages marker, one Home row marked current, and a toggle.
        assert!(html.contains(r#"data-proto="manage.pages""#), "{html}");
        assert!(html.contains(r#"id="manage-pages""#), "{html}");
        assert_eq!(
            html.matches(r#"id="manage-page-home""#).count(),
            1,
            "{html}"
        );
        assert!(html.contains(r#"aria-current="page""#), "{html}");
        assert!(html.contains(r#"id="manage-pages-toggle""#), "{html}");
        assert!(html.contains(r#"aria-expanded="true""#), "{html}");
        assert!(
            html.contains(r#"aria-controls="manage-pages-list""#),
            "{html}"
        );
        assert!(html.contains(r#"id="manage-pages-list""#), "{html}");
        // 0083/0084: the toggle is borderless but keeps its 44px target and focus ring.
        let toggle_at = html.find(r#"id="manage-pages-toggle""#).unwrap();
        let tag_end = html[toggle_at..]
            .find('>')
            .map(|end| toggle_at + end)
            .unwrap();
        let toggle = &html[toggle_at..tag_end];
        assert!(!toggle.contains("border-"), "{toggle}");
        // Round 16 follow-up: the toggle sits close to the rail's line, borderless.
        assert!(toggle.contains("md:-mr-3"), "{toggle}");
        assert!(toggle.contains("min-h-11"), "{toggle}");
        assert!(toggle.contains("min-w-11"), "{toggle}");
        assert!(toggle.contains("focus-visible:outline-4"), "{toggle}");

        // Four native disclosure groups, in registry order, the first open, every field once.
        assert_eq!(html.matches("<details").count(), 4, "{html}");
        assert_eq!(html.matches("<summary").count(), 4, "{html}");
        assert!(html.contains(" open"), "{html}");
        for (id, heading) in [
            ("manage-section-overview", "Overview"),
            ("manage-section-roadmap", "Roadmap"),
            ("manage-section-checklist", "Checklist"),
            ("manage-section-surfaces", "Review surfaces"),
        ] {
            assert!(html.contains(&format!(r#"id="{id}""#)), "{id}: {html}");
            assert!(html.contains(heading), "{heading}: {html}");
        }
        let mut cursor = 0;
        for (id, _) in [
            ("manage-section-overview", ""),
            ("manage-section-roadmap", ""),
            ("manage-section-checklist", ""),
            ("manage-section-surfaces", ""),
        ] {
            let at = html.find(&format!(r#"id="{id}""#)).unwrap();
            assert!(at >= cursor, "{id} is out of order: {html}");
            cursor = at;
        }
        for field in shared::site::fields(Page::DEFAULT) {
            let slug = field.slug;
            assert_eq!(
                html.matches(&format!(r#"id="manage-field-{slug}""#))
                    .count(),
                1,
                "{}: {html}",
                field.key
            );
        }

        // 0091/0092: the editor is a closed panel — a right rule, stretched columns, no bottom gap.
        let form_at = html.find(r#"id="manage-form""#).unwrap();
        let form_end = html[form_at..].find('>').map(|end| form_at + end).unwrap();
        let form_tag = &html[form_at..form_end];
        assert!(form_tag.contains("md:border-r"), "{form_tag}");
        assert!(form_tag.contains("md:border-brut-border"), "{form_tag}");
        assert!(html.contains("flex flex-1 flex-col gap-6"), "{html}");
        assert!(
            html.contains("flex flex-1 flex-col gap-8 md:flex-row"),
            "{html}"
        );
        assert!(html.contains("pb-0"), "{html}");

        // 0084 (round 16 follow-up): the content column starts on the rail's line, so the group
        // rules meet it in a corner, while the content inside each group is inset one step.
        assert!(html.contains("md:gap-0"), "{html}");
        assert_eq!(html.matches("md:pl-10").count(), 8, "{html}");
        assert_eq!(html.matches("md:ml-10").count(), 1, "{html}");

        // 0083/0084: the groups are labelled by their names only; the hint lines are gone.
        for hint in [
            "The title over the card.",
            "The artwork, what it says to a screen reader, and the video it opens.",
            "The four links in the footer.",
            "The header's address and the newsletter note.",
        ] {
            assert!(!html.contains(hint), "{hint}: {html}");
        }

        // No display type on /manage (0082), and the closing panel keeps its ids.
        assert!(!html.contains("font-display"), "{html}");
        assert!(html.contains(r#"id="manage-actions""#), "{html}");
        assert!(html.contains(r#"id="manage-save""#), "{html}");
        assert!(html.contains(r#"id="manage-status""#), "{html}");
    }

    /// 0088/0089: the closing panel is the Save button with its state; no status sentence is
    /// visible, the error line is hidden when clean, the live region stays for screen readers, and
    /// the toast stays at the top of the editor for reset and upload (not for a save, 0093).
    #[test]
    fn the_save_panel_carries_the_state_without_a_sentence() {
        let html = dioxus_ssr::render_element(rsx! {
            Manage {
                view: Some(ManageView::Editor {
                    data: ManageData {
                        email: "editor@example.test".to_string(),
                        values: HashMap::new(),
                        saved: Vec::new(),
                    },
                })
            }
        });

        assert!(html.contains(r#"id="manage-save""#), "{html}");
        assert!(html.contains(r#"data-state="clean""#), "{html}");
        assert!(html.contains("data-[state=dirty]:bg-brut-danger"), "{html}");
        assert!(
            html.contains("data-[state=saved]:bg-brut-success"),
            "{html}"
        );
        assert!(html.contains(r#"id="manage-error-line""#), "{html}");
        assert!(html.contains(r#"role="alert""#), "{html}");
        assert!(html.contains("hidden"), "{html}");
        assert!(html.contains(r#"id="manage-status""#), "{html}");
        assert!(html.contains("sr-only"), "{html}");
        assert!(html.contains(r#"id="manage-toast""#), "{html}");
        assert!(
            !html.contains("Everything is at the site default."),
            "{html}"
        );
    }

    /// 0093/0095: the rail halves to 112px, the content's inset lives on the sections' contents so
    /// each group's rule still reaches the right vertical rule, and the failure line is red text
    /// with no box that fades on the button's clock.
    #[test]
    fn the_editor_rail_and_the_closed_rules_match_the_prototype() {
        let html = dioxus_ssr::render_element(rsx! {
            Manage {
                view: Some(ManageView::Editor {
                    data: ManageData {
                        email: "editor@example.test".to_string(),
                        values: HashMap::new(),
                        saved: Vec::new(),
                    },
                })
            }
        });
        let tag_of = |html: &str, id: &str| {
            let at = html.find(&format!(r#"id="{id}""#)).unwrap();
            let end = html[at..].find('>').map(|offset| at + offset).unwrap();
            html[at..end].to_string()
        };

        // 0093: the open rail is half the old width; the collapsed strip is unchanged.
        let pane = tag_of(&html, "manage-pages-pane");
        assert!(pane.contains("md:w-28"), "{pane}");
        assert!(!pane.contains("md:w-56"), "{pane}");

        // 0095: the inset is on the sections' summaries and grids, not on the form, so the
        // full-width `border-t` meets the right rule as it meets the rail's line.
        let form = tag_of(&html, "manage-form");
        assert!(form.contains("md:border-r"), "{form}");
        assert!(!form.contains("md:pr-10"), "{form}");
        assert_eq!(html.matches("md:pr-10").count(), 8, "{html}");
        assert_eq!(html.matches("md:pl-10").count(), 8, "{html}");
        assert_eq!(html.matches("md:ml-10").count(), 1, "{html}");
        // The prototype's wide fields (hero title, hero background, artwork, alt text, contact
        // email, newsletter note) span both columns; the short ones keep one.
        assert_eq!(html.matches("md:col-span-2").count(), 6, "{html}");

        // The port keeps the prototype's ids: the site group's fields drop their storage prefix.
        for id in [
            "manage-field-overview-title",
            "manage-reset-overview-title",
            "manage-field-overview-lead",
            "manage-reset-overview-lead",
        ] {
            assert!(html.contains(&format!(r#"id="{id}""#)), "{id}: {html}");
        }
        assert!(!html.contains("manage-field-overview.title"), "{html}");
        assert!(!html.contains("manage-field-overview.lead"), "{html}");
        let actions = tag_of(&html, "manage-actions");
        assert!(actions.contains("md:ml-10"), "{actions}");
        assert!(actions.contains("md:mr-10"), "{actions}");

        // 0093: red text, no box, fading on the save button's 800ms clock.
        let line = tag_of(&html, "manage-error-line");
        assert!(line.contains("text-brut-danger"), "{line}");
        assert!(!line.contains("border-2"), "{line}");
        assert!(!line.contains("px-3"), "{line}");
        assert!(line.contains("transition-opacity"), "{line}");
    }

    /// 0073/0082: only the editor state has the breadcrumb, the rail and the sections.
    #[test]
    fn the_login_and_setup_have_no_chrome() {
        for view in [ManageView::Login, ManageView::Setup] {
            let html = dioxus_ssr::render_element(rsx! { Manage { view: Some(view.clone()) } });
            assert!(!html.contains("manage-breadcrumb"), "{view:?}: {html}");
            assert!(!html.contains("manage-pages"), "{view:?}: {html}");
            assert!(!html.contains("manage-section-"), "{view:?}: {html}");
            assert!(!html.contains(r#"id="manage-actions""#), "{view:?}: {html}");
        }
    }
}
