use dioxus::prelude::*;

/// Mirrors `#about-hero` in `SPEC/html/about.html` (DESIGN.md section 3).
#[component]
pub fn About() -> Element {
    rsx! {
        document::Title { "{shared::PRODUCT_NAME} | About" }
        section {
            id: "about-hero",
            "data-proto": "about.hero",
            "aria-labelledby": "about-heading",
            class: "py-16 md:py-24 border-b border-brut-border",
            p { class: "font-mono text-xs uppercase tracking-widest text-brut-muted mb-2", "About" }
            h1 { id: "about-heading", class: "text-4xl md:text-5xl font-extrabold tracking-tight", {shared::AUTHOR_NAME} }
            p { class: "mt-4 max-w-2xl text-brut-muted", "Documentary Filmmaker" }
        }
    }
}
