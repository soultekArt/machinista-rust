use maud::{html, Markup};

pub const CARD_ID: &str = "home.film-card";

const IMAGE_CLASS: &str = "w-full aspect-[3/2] object-cover";

pub const CAPTION_ID: &str = "home.film-caption";

/// Released film: poster filling the tile, with its caption on hover **and** on keyboard focus -
/// the same information reachable both ways (review ticket 0028). No film route exists since
/// ticket 0013 dropped them, so the tile is deliberately not a link.
pub fn released_card(_slug: &str, title: &str, poster: &str, alt: &str) -> Markup {
    html! {
        li {
            article data-proto=(CARD_ID) class="group relative block border border-brut-border" title=(title) {
                img src={ "/assets/" (poster) } alt=(alt) class=(IMAGE_CLASS) width="96" height="54";
                div data-proto=(CAPTION_ID)
                    class="absolute inset-x-0 bottom-0 bg-brut-canvas/90 px-3 py-2 font-mono text-xs uppercase tracking-widest text-brut-text opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 transition-opacity duration-150" {
                    (title)
                }
                h3 class="sr-only" { (title) }
                // Keyboard route to the same caption: the card is not a link, so it needs a focusable
                // trigger of its own; `group-focus-within` then shows the caption like hover does.
                button type="button" tabindex="0" aria-expanded="false" aria-label=(format!("{title}: show caption"))
                       class="absolute inset-0 cursor-default bg-transparent focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary" {}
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
