use maud::{html, Markup};

/// Mirror of `#subscribe-form` in SPEC/html/index.html.
pub fn markup() -> Markup {
    inner(None)
}

/// Success state, swapped in for the whole section after a successful POST.
pub fn success(email: &str) -> Markup {
    html! {
        section id="subscribe-form" data-proto="footer.subscribe" aria-labelledby="subscribe-heading" class="md:col-span-2" {
            h2 id="subscribe-heading" class="text-2xl font-bold mb-4" { "Subscribe Form" }
            div role="status" class="max-w-md border-2 border-brut-success px-4 py-3" {
                p class="text-base" { "You're on the list." }
                p class="font-mono text-xs text-brut-muted mt-1" { (email) }
            }
        }
    }
}

/// Error state: keeps the entered e-mail and shows the reason.
pub fn error(email: &str, message: &str) -> Markup {
    inner(Some((email, message)))
}

fn inner(state: Option<(&str, &str)>) -> Markup {
    let email = state.map(|(e, _)| e).unwrap_or_default();
    html! {
        section id="subscribe-form" data-proto="footer.subscribe" aria-labelledby="subscribe-heading" class="md:col-span-2" {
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
