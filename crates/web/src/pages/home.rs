use dioxus::prelude::*;

/// Mirrors `#home-hero` in `SPEC/html/index.html` (DESIGN.md section 3).
#[component]
pub fn Home() -> Element {
    rsx! {
        document::Title { "{shared::PRODUCT_NAME} | Documentary Filmmaker" }
        section {
            id: "home-hero",
            "data-proto": "home.hero",
            "aria-labelledby": "hero-name",
            class: "relative mt-6 md:mt-8 border border-brut-border overflow-hidden",
            img {
                src: "/assets/hero-dust-road.png",
                alt: "Dusty road at dusk with long shadows across the asphalt",
                class: "w-full h-64 md:h-[420px] object-cover opacity-90",
                width: "160",
                height: "90",
            }
            div { class: "absolute inset-0 flex flex-col justify-center gap-2 px-6 md:px-10 bg-gradient-to-r from-brut-canvas/70 to-transparent",
                h1 { id: "hero-name", class: "text-4xl md:text-5xl font-extrabold tracking-tight", {shared::AUTHOR_NAME} }
                p {
                    id: "hero-tagline",
                    class: "font-mono text-xs md:text-sm uppercase tracking-widest text-brut-muted",
                    "Documentary Filmmaker"
                }
            }
        }
    }
}
