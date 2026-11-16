//! `POST` subscribe: the reference PocketBase write (ticket 0024), now a Dioxus server function
//! instead of an HTMX form post. The browser never sees a credential: the collection allows a
//! public create and nothing else.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

/// PocketBase collection the e-mail is written to (`pocketbase/pb_migrations/1750000300_newsletter.js`).
#[cfg(any(feature = "server", test))]
pub const COLLECTION: &str = "newsletter";

/// RFC 5321 caps the path at 64 and the whole address at 254; the field adds no stricter rule.
#[cfg(any(feature = "server", test))]
pub const MAX_EMAIL_LEN: usize = 254;

pub const INVALID_EMAIL: &str = "Enter an email address like name@example.com.";
pub const UNCONFIRMED: &str = "Confirm you want to subscribe.";
pub const REFUSED_EMAIL: &str = "That email address cannot be subscribed. Try another one.";
/// The reason shown when the list, not the address, is the problem; the one message that maps to
/// the prototype's `#subscribe-unavailable` state.
pub const UNAVAILABLE_MESSAGE: &str = "The list is unavailable right now. Try again in a moment.";

/// What a submission turned into. Errors carry the visitor-facing message only: PocketBase bodies
/// can echo request data and never reach the page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Outcome {
    Success { email: String },
    Invalid { email: String },
    Unconfirmed { email: String },
    Refused { email: String },
    Unavailable { email: String },
}

impl Outcome {
    /// The prototype id this state is filed against (DESIGN.md section 3).
    pub fn marker(&self) -> &'static str {
        match self {
            Outcome::Success { .. } => "footer.subscribe-success",
            Outcome::Invalid { .. } | Outcome::Unconfirmed { .. } | Outcome::Refused { .. } => {
                "footer.subscribe-error"
            }
            Outcome::Unavailable { .. } => "footer.subscribe-unavailable",
        }
    }

    fn message(&self) -> Option<&'static str> {
        match self {
            Outcome::Success { .. } => None,
            Outcome::Invalid { .. } => Some(INVALID_EMAIL),
            Outcome::Unconfirmed { .. } => Some(UNCONFIRMED),
            Outcome::Refused { .. } => Some(REFUSED_EMAIL),
            Outcome::Unavailable { .. } => Some(UNAVAILABLE_MESSAGE),
        }
    }
}

/// Trimmed address, or the reason it is refused.
#[cfg(any(feature = "server", test))]
pub fn validate(email: &str) -> Result<String, String> {
    let email = email.trim();
    if email.is_empty() || email.len() > MAX_EMAIL_LEN {
        return Err(INVALID_EMAIL.into());
    }
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(INVALID_EMAIL.into());
    };
    let shaped = !local.is_empty()
        && local.len() <= 64
        && !domain.is_empty()
        && domain.len() >= 3
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.contains(|c: char| c.is_whitespace() || c.is_control());
    // Empty labels anywhere (`double..dot@`, `trailing@example.`); `shaped` only rejects the ends.
    if !shaped || domain.split('.').any(str::is_empty) || local.contains("..") {
        return Err(INVALID_EMAIL.into());
    }
    Ok(email.to_string())
}

/// What PocketBase receives. `consent` is recorded with its timestamp so the opt-in can be shown.
#[cfg(any(feature = "server", test))]
pub fn payload(email: &str) -> serde_json::Value {
    serde_json::json!({
        "email": email,
        "consent": true,
        "consent_at": iso8601_now(),
        "source": "home",
    })
}

#[cfg(any(feature = "server", test))]
fn iso8601_now() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    iso8601(now.as_secs())
}

/// Civil date from Unix seconds (Howard Hinnant's days-to-civil), so no date crate is needed.
#[cfg(any(feature = "server", test))]
fn iso8601(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// The write itself, against `base` so a test can point it at a stand-in.
#[cfg(feature = "server")]
pub async fn accept(email: &str, consent: bool, base: &str) -> Outcome {
    let typed = email.to_string();
    let Ok(email) = validate(&typed) else {
        return Outcome::Invalid { email: typed };
    };
    if !consent {
        return Outcome::Unconfirmed { email };
    }
    match post_record(base, &email).await {
        Ok(()) => Outcome::Success { email },
        // The reason is logged, never shown: PocketBase errors can echo request bodies.
        Err(status) => {
            tracing::warn!("subscribe: PocketBase write failed with {status}");
            if status == 422 {
                Outcome::Refused { email }
            } else {
                Outcome::Unavailable { email }
            }
        }
    }
}

/// POST one record. The collection's create rule allows a public create and nothing else, so no
/// admin token is involved and the browser never sees a credential.
#[cfg(feature = "server")]
async fn post_record(base: &str, email: &str) -> Result<(), u16> {
    let response = reqwest::Client::new()
        .post(format!("{base}/api/collections/{COLLECTION}/records"))
        .json(&payload(email))
        .send()
        .await
        .map_err(|_| 502u16)?;
    // PocketBase refuses a duplicate unique e-mail, or a record its own validators reject, with
    // 400. That is the visitor's to fix (422), not an outage (502); the message names the address
    // rather than a reason.
    match response.status().as_u16() {
        400 => Err(422),
        status if (200..300).contains(&status) => Ok(()),
        status => Err(status),
    }
}

/// The address the write goes to; env, so a deploy sets it once.
#[cfg(feature = "server")]
fn pocketbase_base() -> String {
    std::env::var("POCKETBASE_URL").unwrap_or_else(|_| "http://pocketbase:8090".into())
}

#[server]
pub async fn subscribe(email: String, consent: bool) -> Result<Outcome, ServerFnError> {
    Ok(accept(&email, consent, &pocketbase_base()).await)
}

/// The form's two fields, as the browser holds them.
#[cfg(target_arch = "wasm32")]
fn read_fields() -> (String, bool) {
    use wasm_bindgen::JsCast;
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return (String::new(), false);
    };
    let field = |id: &str| {
        doc.get_element_by_id(id)
            .and_then(|el| el.dyn_into::<web_sys::HtmlInputElement>().ok())
    };
    let email = field("subscribe-email")
        .map(|input| input.value())
        .unwrap_or_default();
    let consent = field("subscribe-consent").is_some_and(|input| input.checked());
    (email, consent)
}

#[cfg(not(target_arch = "wasm32"))]
fn read_fields() -> (String, bool) {
    (String::new(), false)
}

const INPUT_CLASS: &str = "bg-brut-surface border-2 border-brut-border px-3 py-2 text-base text-brut-text placeholder:text-brut-muted focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary";
const BUTTON_CLASS: &str = "self-start bg-brut-text text-brut-canvas font-mono text-sm uppercase tracking-widest border-2 border-brut-text px-6 py-2 hover:border-brut-primary hover:text-brut-primary hover:bg-transparent focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150 disabled:opacity-50";

/// `#subscribe-form` and its three states (DESIGN.md section 3). The section id never changes; the
/// `data-proto` marker names the state, so a comment still finds its element.
#[component]
pub fn SubscribeForm() -> Element {
    let mut state = use_signal(|| Outcome::Success {
        email: String::new(),
    });
    let mut pending = use_signal(|| false);
    // Nothing binds to the fields while the visitor types: a re-render would rewrite the input's
    // value and clear it. The submit event carries the values instead (`event.get_first`).

    let submitted = matches!(&*state.read(), Outcome::Success { email } if email.is_empty());
    let marker = if submitted {
        "footer.subscribe"
    } else {
        state.read().marker()
    };
    let message = if submitted {
        None
    } else {
        state.read().message()
    };
    let succeeded = !submitted && matches!(&*state.read(), Outcome::Success { .. });
    let entered = match &*state.read() {
        Outcome::Success { email }
        | Outcome::Invalid { email }
        | Outcome::Unconfirmed { email }
        | Outcome::Refused { email }
        | Outcome::Unavailable { email } => email.clone(),
    };

    rsx! {
        section {
            id: "subscribe-form",
            "data-proto": marker,
            "aria-labelledby": "subscribe-heading",
            h2 { id: "subscribe-heading", class: "font-display text-xl mb-4", "Subscribe" }
            if succeeded {
                div { role: "status", class: "max-w-md border-2 border-brut-success px-4 py-3",
                    p { id: "subscribe-success-message", class: "text-base", "You're on the list." }
                    p { id: "subscribe-success-email", class: "font-mono text-xs text-brut-muted mt-1", {entered} }
                }
            } else {
                form {
                    class: "max-w-md flex flex-col gap-4",
                    onsubmit: move |event| {
                        event.prevent_default();
                        // Read the two fields from the DOM: the submit event does not carry the
                        // current values, and a bound input clears itself on every keystroke.
                        let (email, ok) = read_fields();
                        // The async block owns its copy; it must not borrow the field's holder.
                        let submitted = email.clone();
                        pending.set(true);
                        spawn(async move {
                            match subscribe(email, ok).await {
                                Ok(outcome) => state.set(outcome),
                                Err(_) => state.set(Outcome::Unavailable { email: submitted }),
                            }
                            pending.set(false);
                        });
                    },
                    p {
                        id: "subscribe-status",
                        role: "status",
                        "aria-live": "polite",
                        class: "sr-only",
                        {message.unwrap_or_default()}
                    }
                    div { class: "flex flex-col gap-1",
                        label { r#for: "subscribe-email", class: "font-mono text-xs uppercase tracking-widest text-brut-muted",
                            "Email address " span { "aria-hidden": "true", "*" }
                        }
                        input {
                            id: "subscribe-email",
                            name: "email",
                            r#type: "email",
                            required: true,
                            autocomplete: "email",
                            // No input handler, so this value is only written when the section
                            // re-renders (after a submit), which is when the address must persist.
                            value: entered.clone(),
                            "aria-invalid": message.map(|_| "true"),
                            "aria-describedby": message.map(|_| "subscribe-error"),
                            class: INPUT_CLASS,

                        }
                        if let Some(message) = message {
                            p { id: "subscribe-error", role: "alert", class: "text-sm text-brut-danger", {message} }
                        }
                    }
                    div { class: "flex items-start gap-2",
                        input {
                            id: "subscribe-consent",
                            name: "consent",
                            r#type: "checkbox",
                            required: true,
                            class: "mt-1 size-4 bg-brut-surface border-2 border-brut-border accent-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary",

                        }
                        label { r#for: "subscribe-consent", class: "text-sm text-brut-muted font-mono",
                            "Yes, subscribe me to the newsletter. " span { "aria-hidden": "true", "*" }
                        }
                    }
                    button {
                        r#type: "submit",
                        disabled: pending(),
                        class: BUTTON_CLASS,
                        "Subscribe"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The section is the prototype's: same heading, same slot in the footer grid (0035).
    #[test]
    fn the_section_heading_and_grid_slot_match_the_prototype() {
        let html = dioxus_ssr::render_element(rsx! { SubscribeForm {} });

        assert!(html.contains(r#"id="subscribe-heading""#), "{html}");
        assert!(
            html.contains("font-display text-xl mb-4"),
            "the prototype's heading classes"
        );
        assert!(html.contains(">Subscribe<"), "{html}");
        assert!(!html.contains("Subscribe Form"), "no template copy left");
        assert!(!html.contains("col-span-2"), "the form keeps its column");
    }

    #[test]
    fn each_state_carries_the_prototypes_marker() {
        for (outcome, marker) in [
            (
                Outcome::Success {
                    email: "x@example.com".into(),
                },
                "footer.subscribe-success",
            ),
            (
                Outcome::Invalid { email: "x".into() },
                "footer.subscribe-error",
            ),
            (
                Outcome::Unconfirmed {
                    email: "x@example.com".into(),
                },
                "footer.subscribe-error",
            ),
            (
                Outcome::Refused {
                    email: "x@example.com".into(),
                },
                "footer.subscribe-error",
            ),
            (
                Outcome::Unavailable {
                    email: "x@example.com".into(),
                },
                "footer.subscribe-unavailable",
            ),
        ] {
            assert_eq!(outcome.marker(), marker);
        }
    }

    #[test]
    fn the_unavailable_state_names_the_outage_not_the_address() {
        let outcome = Outcome::Unavailable {
            email: "x@example.com".into(),
        };
        assert_eq!(outcome.message(), Some(UNAVAILABLE_MESSAGE));
    }

    #[test]
    fn validation_rejects_the_shapes_0024_pinned() {
        for bad in [
            "",
            "  ",
            "double..dot@example.com",
            "trailing@example.",
            "@example.com",
            "a b@example.com",
        ] {
            assert!(validate(bad).is_err(), "{bad}");
        }
        assert_eq!(validate(" name@example.com ").unwrap(), "name@example.com");
        // `b.c` is a legal short domain under the rule ported from 0024 (3+ chars, a dot, no empty
        // label); only the empty-label and length rules above are refused.
        assert_eq!(validate("a@b.c").unwrap(), "a@b.c");
    }
}
