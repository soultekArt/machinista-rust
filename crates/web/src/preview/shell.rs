//! The review shell: the bar, the frame and the Inspect sidebar, as Dioxus components. A page is
//! shown by the frame, which loads the same route with `?__preview_frame=1`; that request renders
//! the page and nothing else, so the reviewed document is byte-for-byte what prod renders.
//!
//! The shell is only compiled with the `preview` feature (ADR 0001).

use dioxus::prelude::*;
use shared::site;

/// The shell's stylesheet, kept out of Tailwind: it is built at runtime, after Tailwind compiled.
pub const SHELL_CSS: &str = include_str!("shell.css");

/// `?__preview_frame=1`: the frame asks for the page without the shell.
pub const FRAME_PARAM: &str = "__preview_frame";

/// What a request is: the frame's clean document, and the path the shell shows.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Request {
    pub is_frame: bool,
    pub path: String,
}

impl Request {
    /// The frame's own URL, and a navigation inside it. An in-frame link is cross-path, so the
    /// referer is compared by origin and flag only, never by path (the "click Home twice" bug).
    #[cfg(feature = "server")]
    pub fn current() -> Self {
        let Some(ctx) = dioxus::fullstack::FullstackContext::current() else {
            return Self::default();
        };
        let (uri, flagged, referer, host) = {
            let parts = ctx.parts_mut();
            let query = parts.uri.query().unwrap_or_default();
            let header = |name: &str| {
                parts
                    .headers
                    .get(name)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_string)
            };
            (
                parts.uri.path().to_string(),
                query
                    .split('&')
                    .any(|pair| pair == format!("{FRAME_PARAM}=1")),
                header("referer"),
                header("host"),
            )
        };
        let from_frame = match (host, referer) {
            (Some(host), Some(referer)) => reqwest::Url::parse(&referer).is_ok_and(|url| {
                url.host_str() == Some(host.split(':').next().unwrap_or(&host))
                    && url
                        .query_pairs()
                        .any(|(key, value)| key == FRAME_PARAM && value == "1")
            }),
            _ => false,
        };
        Self {
            is_frame: flagged || from_frame,
            path: uri,
        }
    }

    /// The wasm client hydrates the same document; it must keep the frame a frame, or the shell
    /// renders inside itself after hydration.
    #[cfg(target_arch = "wasm32")]
    pub fn current() -> Self {
        let Some(window) = web_sys::window() else {
            return Self::default();
        };
        let search = window.location().search().unwrap_or_default();
        let path = window.location().pathname().unwrap_or_default();
        Self {
            is_frame: search
                .split('&')
                .any(|pair| pair == format!("{FRAME_PARAM}=1")),
            path,
        }
    }

    #[cfg(not(any(feature = "server", target_arch = "wasm32")))]
    pub fn current() -> Self {
        Self::default()
    }
}

/// A prototype the shell can offer: the toggle without the file would load a 404.
#[cfg(feature = "server")]
pub fn has_prototype(view: &str) -> bool {
    let dirs = super::PreviewConfig::from_env().html_dirs;
    dirs.iter()
        .any(|dir| dir.join(format!("{view}.html")).is_file())
}

#[cfg(not(feature = "server"))]
pub fn has_prototype(_view: &str) -> bool {
    false
}

#[component]
pub fn Shell() -> Element {
    let request = Request::current();
    let path = if request.path.is_empty() {
        "/".to_string()
    } else {
        request.path.clone()
    };
    let resolved = site::view_for_path(&path);
    let view = resolved.map(|view| view.prototype).unwrap_or_default();
    let page = resolved
        .and_then(|view| view.page)
        .map(|page| page.key())
        .unwrap_or_default();
    let prototype = !view.is_empty() && has_prototype(view);
    let src = format!("{path}?{FRAME_PARAM}=1");

    rsx! {
        style { dangerous_inner_html: SHELL_CSS }
        div { id: "preview-bar",
            span { "Preview mode" }
            // 0078: the prototype's own states, built from what the loaded prototype declares. The
            // bar keeps its height: the list scrolls sideways, it never wraps.
            div {
                id: "preview-states",
                class: "states",
                role: "group",
                "aria-label": "Prototype state",
                hidden: true
            }
            div { class: "actions",
                if prototype {
                    button {
                        r#type: "button",
                        "data-preview-action": "prototype",
                        "aria-controls": "preview-frame",
                        "aria-pressed": "false",
                        "Prototype"
                    }
                }
                button {
                    r#type: "button",
                    "data-preview-action": "inspect",
                    "aria-controls": "preview-inspect",
                    "aria-pressed": "false",
                    "Inspect"
                }
            }
        }
        // The reviewed page, and the shell's only content. The frame loads the clean document, so
        // it shows the page, never a second shell.
        iframe {
            id: "preview-frame",
            name: "preview-frame",
            title: "Reviewed page",
            "data-view": view,
            "data-page": page,
            "data-path": "{path}",
            "data-display": "app",
            "data-screen": "desktop",
            src: "{src}",
        }
        aside {
            id: "preview-inspect",
            "data-view": view,
            "aria-label": "Review comments",
            hidden: true,
        }
        script { src: "{super::inspect_js_src()}", defer: true }
    }
}
