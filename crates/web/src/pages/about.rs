use dioxus::prelude::*;

use crate::ui::button::{Button, ButtonVariant};

#[component]
pub fn About() -> Element {
    rsx! {
        main {
            id: "main-content",
            "data-proto": "layout.main",
            class: "flex-1 max-w-6xl w-full mx-auto px-4 md:px-8",
            section {
                id: "about-hero",
                "data-proto": "about.hero",
                class: "py-16 md:py-24 flex flex-col gap-6",
                h1 { class: "text-4xl md:text-5xl font-extrabold text-brut-text", "About" }
                Button { href: "/", variant: ButtonVariant::Outline, "Home" }
            }
        }
    }
}
