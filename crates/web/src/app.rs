use dioxus::prelude::*;

use crate::layout::Shell;
use crate::pages::{about::About, home::Home};

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home {},
    #[route("/about")]
    About {},
}

/// The document head, shared by the page and the review shell: same manifest, icons, theme colour
/// and stylesheet as the prototype.
#[component]
fn Head() -> Element {
    rsx! {
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1.0" }
        document::Meta { name: "theme-color", content: "#0A0A0A" }
        document::Link { rel: "manifest", href: "/assets/manifest.webmanifest" }
        document::Link { rel: "icon", href: "/assets/icons/favicon.svg", r#type: "image/svg+xml" }
        document::Link { rel: "apple-touch-icon", href: "/assets/icons/icon-192.png" }
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link { rel: "preconnect", href: "https://fonts.gstatic.com", crossorigin: "anonymous" }
        // One stylesheet for prototype and app: Tailwind v4 built into SPEC/assets (DESIGN.md 4).
        document::Link { rel: "stylesheet", href: "/assets/tailwind.css" }
    }
}

#[component]
pub fn App() -> Element {
    // Review mode wraps the page in the shell; the frame asks for the page alone, with the picker
    // that reports selections to the shell. Prod renders the page and nothing else (ADR 0001).
    #[cfg(feature = "preview")]
    {
        let request = crate::preview::shell::Request::current();
        if !request.is_frame {
            return rsx! {
                Head {}
                crate::preview::shell::Shell {}
            };
        }
        return rsx! {
            Head {}
            Router::<Route> {}
            script { dangerous_inner_html: crate::preview::PICKER_JS }
        };
    }

    #[cfg(not(feature = "preview"))]
    rsx! {
        Head {}
        Router::<Route> {}
        // Only a build without review tooling registers the worker: a cached page could
        // resurrect the review shell (0021).
        script { dangerous_inner_html: crate::pwa::REGISTER_JS }
    }
}
