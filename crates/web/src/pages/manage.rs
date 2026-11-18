//! `/manage` (ticket 0060): the editor's sign-in and the Home content form, matching
//! `SPEC/html/manage.html`. The server renders the login state; the client checks the session and
//! shows the editor (the Dioxus 0.7 hydration limit, recorded in 0061).

use std::collections::HashMap;

use dioxus::prelude::*;
use shared::content::{fields, FieldKind, Page};

const LABEL: &str = "font-mono text-xs uppercase tracking-widest text-brut-muted";
const INPUT: &str = "w-full bg-brut-surface border-2 border-brut-border px-3 py-2 text-base text-brut-text focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary";
const TAG: &str = "font-mono text-[0.65rem] uppercase tracking-widest text-brut-muted border border-brut-border px-1.5 py-0.5";
const TAG_SAVED: &str = "font-mono text-[0.65rem] uppercase tracking-widest text-brut-primary border border-brut-primary px-1.5 py-0.5";
const RESET: &str = "inline-flex min-h-11 items-center font-mono text-xs uppercase tracking-widest text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary";
const PRIMARY: &str = "inline-flex min-h-11 items-center justify-center bg-brut-primary text-brut-canvas font-mono text-sm uppercase tracking-widest border-2 border-brut-primary px-6 py-2 hover:bg-transparent hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary focus-visible:transition-none transition-colors duration-150";

use shared::content::ManageData;

#[cfg(target_arch = "wasm32")]
async fn load_state() -> Option<ManageData> {
    gloo_net::http::Request::get("/manage/state")
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()
}

#[cfg(not(target_arch = "wasm32"))]
async fn load_state() -> Option<ManageData> {
    None
}

#[cfg(target_arch = "wasm32")]
async fn save_fields(values: HashMap<String, String>) -> Result<(), String> {
    let body = serde_json::json!({ "page": "home", "values": values });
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
async fn save_fields(_values: HashMap<String, String>) -> Result<(), String> {
    Err("not in the browser".to_string())
}

#[cfg(target_arch = "wasm32")]
async fn reset_fields(key: String) -> Result<(), String> {
    let body = serde_json::json!({ "page": "home", "key": key });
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
async fn reset_fields(_key: String) -> Result<(), String> {
    Err("not in the browser".to_string())
}

#[cfg(target_arch = "wasm32")]
async fn upload_image(key: String, file: dioxus::html::FileData) -> Result<(), String> {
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
    form.append_with_str("page", "home").ok();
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
async fn upload_image(_key: String, _file: dioxus::html::FileData) -> Result<(), String> {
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

#[component]
pub fn Manage() -> Element {
    let state = use_resource(move || async move { load_state().await });
    let mut status = use_signal(String::new);
    let error = use_signal(|| false);

    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let mut error = error;
        use_hook(move || {
            let window = web_sys::window();
            let from_query = window
                .as_ref()
                .and_then(|window| window.location().search().ok())
                .is_some_and(|search| search.contains("error="));
            error.set(from_query);
            if let (Some(window), Some(document)) =
                (window, web_sys::window().and_then(|w| w.document()))
            {
                if let (Ok(path), Ok(search)) =
                    (window.location().pathname(), window.location().search())
                {
                    let next = format!("{path}{search}");
                    for id in ["manage-signin-next", "manage-signout-next"] {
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

    let loaded = state.value().cloned();
    let is_editor = matches!(&loaded, Some(Some(_)));
    let initial = match &loaded {
        Some(Some(data)) => data.values.clone(),
        _ => HashMap::new(),
    };

    rsx! {
        section {
            id: "manage-page",
            "data-proto": "manage.page",
            "data-state": if is_editor { "editor" } else { "login" },
            class: if is_editor {
                "w-full flex-1 py-10 md:py-16 flex flex-col gap-10"
            } else {
                "w-full flex-1 py-10 md:py-16 flex flex-col gap-10 justify-center"
            },
            if let Some(Some(data)) = &loaded {
                header { id: "manage-intro", class: "flex flex-col gap-3",
                    p { class: LABEL, "Soultek · Content" }
                    h1 { id: "manage-title", class: "font-display text-3xl md:text-4xl leading-tight", "Manage" }
                    p { class: "max-w-xl text-brut-muted", "The home page's words, artwork and links. Only the editor account can change them." }
                }
                div { id: "manage-editor", "data-proto": "manage.editor", class: "flex flex-col gap-8",
                    div { class: "flex flex-col gap-4 md:flex-row md:items-start md:justify-between",
                        div { class: "flex flex-col gap-2",
                            h2 { class: "font-display text-2xl", "Home page" }
                            p { class: "text-sm text-brut-muted", "Changes are live as soon as you save. An empty field falls back to the site's default." }
                            p { class: LABEL, "Signed in as {data.email}" }
                        }
                        form { action: "/manage/sign-out", method: "post",
                            input { id: "manage-signout-next", r#type: "hidden", name: "next", value: "/manage" }
                            button { id: "manage-signout", r#type: "submit", class: RESET, "Sign out" }
                        }
                    }
                    form {
                        id: "manage-form",
                        class: "grid grid-cols-1 gap-6 md:grid-cols-2",
                        onsubmit: move |event| {
                            event.prevent_default();
                            let changed: HashMap<String, String> = read_values()
                                .into_iter()
                                .filter(|(key, value)| initial.get(key) != Some(value))
                                .collect();
                            spawn(async move {
                                match save_fields(changed).await {
                                    Ok(()) => {
                                        status.set("Saved. The home page shows the new values.".to_string());
                                        reload_soon();
                                    }
                                    Err(err) => status.set(format!("Not saved: {err}")),
                                }
                            });
                        },
                        for field in fields(Page::Home) {
                            {
                                let slug = field.key.replace(['.', '_'], "-");
                                let value = data.values.get(field.key).cloned().unwrap_or_default();
                                let saved = data.saved.iter().any(|key| key == field.key);
                                let full = field.kind == FieldKind::Multiline || field.kind.is_image();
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
                                                                match reset_fields(key).await {
                                                                    Ok(()) => {
                                                                        status.set("Reset. The page shows the default.".to_string());
                                                                        reload_soon();
                                                                    }
                                                                    Err(err) => status.set(format!("Not reset: {err}")),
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
                                                {value.clone()}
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
                                                                let key = key.clone();
                                                                spawn(async move {
                                                                    match upload_image(key, file).await {
                                                                        Ok(()) => {
                                                                            status.set("Artwork uploaded. The page shows it after the reload.".to_string());
                                                                            reload_soon();
                                                                        }
                                                                        Err(err) => status.set(format!("Not uploaded: {err}")),
                                                                    }
                                                                });
                                                            }
                                                        },
                                                        class: "block w-full text-sm text-brut-muted file:mr-4 file:min-h-11 file:cursor-pointer file:border-2 file:border-brut-border file:bg-brut-surface file:px-4 file:font-mono file:text-xs file:uppercase file:tracking-widest file:text-brut-text hover:file:border-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary",
                                                    }
                                                    p { class: "text-sm text-brut-muted", "PNG, JPEG or WebP, up to 5 MB. Upload wiring is next; the current artwork is above." }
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
                                                value: "{value}",
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "md:col-span-2 flex flex-col gap-4 border-t border-brut-border pt-6 md:flex-row md:items-center md:justify-between",
                            p { id: "manage-status", role: "status", "aria-live": "polite", class: "text-sm text-brut-muted",
                                if status().is_empty() { "Everything is at the site default." } else { {status()} }
                            }
                            button { id: "manage-save", r#type: "submit", class: PRIMARY, "Save changes" }
                        }
                    }
                }
            } else {
                // Logged out (0064): only the sign-in card, centred both ways under the header.
                div { id: "manage-login", "data-proto": "manage.login", class: "w-full max-w-md mx-auto border-2 border-brut-border bg-brut-surface p-6 md:p-8",
                    h1 { id: "manage-title", class: "font-display text-2xl", "Sign in" }
                    p { class: "mt-2 text-sm text-brut-muted", "The editor account, not the public site." }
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
                        if error() {
                            p { id: "manage-error", role: "alert", class: "border-2 border-brut-danger px-3 py-2 text-sm text-brut-text",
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

/// The input values on submit, read from the DOM by id (the subscribe form's pattern).
#[cfg(target_arch = "wasm32")]
fn read_values() -> HashMap<String, String> {
    use wasm_bindgen::JsCast;

    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return HashMap::new();
    };
    let mut values = HashMap::new();
    for field in fields(Page::Home) {
        if field.kind.is_image() {
            continue;
        }
        let slug = field.key.replace(['.', '_'], "-");
        let value = document
            .get_element_by_id(&format!("manage-field-{slug}"))
            .and_then(|element| {
                if field.kind == FieldKind::Multiline {
                    element
                        .dyn_into::<web_sys::HtmlTextAreaElement>()
                        .ok()
                        .map(|input| input.value())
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
fn read_values() -> HashMap<String, String> {
    HashMap::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0064/0065: a logged-out `/manage` is only the sign-in card, centred under the header, and the
    /// card's "Sign in" is the page's one `h1` carrying `#manage-title`.
    #[test]
    fn the_login_state_is_only_the_centred_card() {
        let html = dioxus_ssr::render_element(rsx! { Manage {} });

        assert!(html.contains(r#"data-state="login""#), "{html}");
        assert!(html.contains("justify-center"), "{html}");
        assert_eq!(html.matches("<h1").count(), 1, "{html}");
        assert!(html.contains(r#"<h1 id="manage-title""#), "{html}");
        assert!(html.contains("Sign in"), "{html}");
        assert!(html.contains("mx-auto"), "{html}");
        // The intro belongs to the editor state only.
        assert!(!html.contains("Soultek · Content"), "{html}");
        assert!(
            !html.contains("The home page's words, artwork and links."),
            "{html}"
        );
    }
}
