use maud::{html, Markup};

pub const CARD_ID: &str = "home.film-card";

const IMAGE_CLASS: &str = "w-full aspect-[3/2] object-cover";

/// Released film: poster filling the tile. No film route exists since ticket 0013 dropped
/// them, so the tile is deliberately not a link.
pub fn released_card(_slug: &str, title: &str, poster: &str, alt: &str) -> Markup {
    html! {
        li {
            article data-proto=(CARD_ID) class="block relative border border-brut-border" title=(title) {
                img src={ "/assets/" (poster) } alt=(alt) class=(IMAGE_CLASS) width="96" height="54";
                h3 class="sr-only" { (title) }
            }
        }
    }
}

/// Not-yet-released film: poster plus its status label, no link.
pub fn coming_soon_card(title: &str, poster: &str, alt: &str, status: &str) -> Markup {
    html! {
        li {
            article data-proto=(CARD_ID) class="relative border border-brut-border" {
                img src={ "/assets/" (poster) } alt=(alt) class=(IMAGE_CLASS) width="96" height="54";
                p class="absolute bottom-3 left-4 px-2 py-1 text-xs font-mono uppercase tracking-widest text-brut-text bg-brut-canvas/80" {
                    span class="sr-only" { (title) ": " }
                    (status)
                }
            }
        }
    }
}
