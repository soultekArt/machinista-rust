use dioxus::prelude::*;
use shared::site;

use crate::layout::Shell;
use crate::pages::home::Home;
use crate::pages::manage::Manage;

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home {},
    #[route("/manage")]
    Manage {},
}

/// The document head, shared by the page and the review shell: the dashboard title, the manifest,
/// the shared stylesheet and the motion layer (DESIGN.md section 4).
#[component]
fn Head() -> Element {
    let description = site::PWA_DESCRIPTION;
    let og_title = format!("{} | {}", site::PRODUCT_TAGLINE, site::PRODUCT_NAME);
    rsx! {
        document::Title { "Machinista Rust review dashboard" }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1.0" }
        document::Meta { name: "theme-color", content: site::THEME_COLOR }
        document::Meta { name: "description", content: description }
        document::Meta { name: "page-type", content: "software" }
        document::Meta { name: "site-kind", content: "software" }
        document::Link { rel: "manifest", href: "/static/manifest.webmanifest" }
        document::Link { rel: "icon", href: "/static/icons/favicon.svg", r#type: "image/svg+xml" }
        document::Link { rel: "apple-touch-icon", href: "/static/icons/icon-192.png" }
        // One stylesheet for prototype and app: Tailwind v4 built into SPEC/assets (DESIGN.md 4).
        document::Link { rel: "stylesheet", href: "/static/tailwind.css" }
        // The dashboard's motion layer, linked by the prototype as well (DESIGN.md 4).
        document::Link { rel: "stylesheet", href: "/static/motion.css" }
        document::Script { "document.documentElement.classList.add('m-enter');setTimeout(()=>document.documentElement.classList.add('m-enter-done'),700)" }
        document::Meta { property: "og:title", content: og_title.clone() }
        document::Meta { property: "og:description", content: description }
        document::Meta { property: "og:image", content: site::OG_IMAGE }
        document::Meta { property: "og:type", content: "website" }
        document::Meta { name: "twitter:card", content: "summary_large_image" }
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
