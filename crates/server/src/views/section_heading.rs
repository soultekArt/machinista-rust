use maud::{html, Markup};

/// Centred overline + "Latest Films"-style heading used by both home sections.
pub fn section_heading(overline: &str, heading: &str, heading_id: &str) -> Markup {
    html! {
        div class="text-center mb-8 md:mb-12" {
            p class="font-mono text-xs uppercase tracking-widest text-brut-muted mb-2" { (overline) }
            h2 id=(heading_id) class="text-2xl md:text-3xl font-bold" { (heading) }
        }
    }
}
