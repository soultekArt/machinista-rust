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

#[component]
pub fn App() -> Element {
    rsx! {
        // The document head mirrors SPEC/html: same manifest, icons, theme colour and stylesheet.
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1.0" }
        document::Meta { name: "theme-color", content: "#0A0A0A" }
        document::Link { rel: "manifest", href: "/assets/manifest.webmanifest" }
        document::Link { rel: "icon", href: "/assets/icons/favicon.svg", r#type: "image/svg+xml" }
        document::Link { rel: "apple-touch-icon", href: "/assets/icons/icon-192.png" }
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link { rel: "preconnect", href: "https://fonts.gstatic.com", crossorigin: "anonymous" }
        // One stylesheet for prototype and app: Tailwind v4 built into SPEC/assets (DESIGN.md 4).
        document::Link { rel: "stylesheet", href: "/assets/tailwind.css" }
        Router::<Route> {}
    }
}
