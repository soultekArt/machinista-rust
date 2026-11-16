use maud::{html, Markup};

/// Mirror of `#subscribe-form` in SPEC/html/index.html.
pub fn markup() -> Markup {
    inner(None)
}

/// Success state (`#subscribe-success` in the prototype), swapped in for the whole section after a
/// successful POST: `hx-swap="outerHTML"` targets `#subscribe-form`, so the id stays.
pub fn success(email: &str) -> Markup {
    html! {
        section id="subscribe-form" data-proto="footer.subscribe-success" aria-labelledby="subscribe-heading" class="md:col-span-2" {
            h2 id="subscribe-heading" class="text-2xl font-bold mb-4" { "Subscribe Form" }
            div role="status" class="max-w-md border-2 border-brut-success px-4 py-3" {
                p id="subscribe-success-message" class="text-base" { "You're on the list." }
                p id="subscribe-success-email" class="font-mono text-xs text-brut-muted mt-1" { (email) }
            }
        }
    }
}

/// Error state (`#subscribe-error`): keeps the entered e-mail and shows the reason.
pub fn error(email: &str, message: &str) -> Markup {
    inner(Some((email, message)))
}

/// The list could not be reached (`#subscribe-unavailable`); no raw backend error reaches the page.
pub fn unavailable(email: &str) -> Markup {
    inner(Some((email, UNAVAILABLE_MESSAGE)))
}

/// The reason shown when the list, not the address, is the problem; the one message that maps to
/// the prototype's `#subscribe-unavailable` state.
pub const UNAVAILABLE_MESSAGE: &str = "The list is unavailable right now. Try again in a moment.";

/// The error state's `data-proto`, matching the prototype id the comment is filed against.
fn error_marker(message: &str) -> &'static str {
    if message == UNAVAILABLE_MESSAGE {
        "footer.subscribe-unavailable"
    } else {
        "footer.subscribe-error"
    }
}

fn inner(state: Option<(&str, &str)>) -> Markup {
    let email = state.map(|(email, _)| email).unwrap_or_default();
    // The id is the HTMX swap target and never changes; `data-proto` names the state.
    let marker = state.map_or("footer.subscribe", |(_, message)| error_marker(message));
    html! {
        section id="subscribe-form" data-proto=(marker) aria-labelledby="subscribe-heading" class="md:col-span-2" {
            h2 id="subscribe-heading" class="text-2xl font-bold mb-4" { "Subscribe Form" }
            form hx-post="/subscribe" hx-target="#subscribe-form" hx-swap="outerHTML"
                 hx-disabled-elt="find button"
                 class="max-w-md flex flex-col gap-4" {
                div class="flex flex-col gap-1" {
                    label for="subscribe-email" class="font-mono text-xs uppercase tracking-widest text-brut-muted" {
                        "Email address " span aria-hidden="true" { "*" }
                    }
                    input id="subscribe-email" name="email" type="email" required autocomplete="email"
                          value=[(!email.is_empty()).then_some(email)]
                          aria-invalid=[state.is_some().then_some("true")]
                          aria-describedby=[state.map(|_| "subscribe-error")]
                          class="bg-brut-surface border-2 border-brut-border px-3 py-2 text-base text-brut-text placeholder:text-brut-muted focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary";
                    @if let Some((_, message)) = state {
                        p id="subscribe-error" role="alert" class="text-sm text-brut-danger" { (message) }
                    }
                }
                div class="flex items-start gap-2" {
                    input id="subscribe-consent" name="consent" type="checkbox" required
                          class="mt-1 size-4 bg-brut-surface border-2 border-brut-border accent-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary";
                    label for="subscribe-consent" class="text-sm text-brut-muted font-mono" {
                        "Yes, subscribe me to your newsletter. " span aria-hidden="true" { "*" }
                    }
                }
                button type="submit"
                       class="self-start bg-brut-text text-brut-canvas font-mono text-sm uppercase tracking-widest border-2 border-brut-text px-6 py-2 hover:border-brut-primary hover:text-brut-primary hover:bg-transparent focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150 disabled:opacity-50" {
                    "Subscribe"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_state_carries_the_prototypes_marker_and_keeps_the_swap_target_id() {
        for (markup, marker) in [
            (markup(), "footer.subscribe"),
            (
                error(
                    "x@example.com",
                    "Enter an email address like name@example.com.",
                ),
                "footer.subscribe-error",
            ),
            (unavailable("x@example.com"), "footer.subscribe-unavailable"),
        ] {
            let html = markup.into_string();
            assert!(html.contains("id=\"subscribe-form\""), "{marker}: {html}");
            assert!(
                html.contains(&format!("data-proto=\"{marker}\"")),
                "{marker}: {html}"
            );
        }
        let success = success("x@example.com").into_string();
        assert!(success.contains("data-proto=\"footer.subscribe-success\""));
        assert!(success.contains("id=\"subscribe-form\""));
    }

    #[test]
    fn the_unavailable_state_names_the_outage_not_the_address() {
        let html = unavailable("x@example.com").into_string();
        assert!(html.contains(UNAVAILABLE_MESSAGE));
        assert!(html.contains("role=\"alert\""));
        assert!(html.contains("aria-invalid=\"true\""));
    }
}
