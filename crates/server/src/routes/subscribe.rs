//! `POST /subscribe` (ticket 0024): the reference HTMX -> PocketBase write. The form posts as a
//! normal form body and the response replaces `#subscribe-form`, so it works with HTMX and without.

use axum::{
    extract::Form,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use serde::Deserialize;

use crate::views::subscribe_form;

/// PocketBase collection the e-mail is written to (`pocketbase/pb_migrations/1750000300_newsletter.js`).
pub const COLLECTION: &str = "newsletter";

/// RFC 5321 caps the path at 64 and the whole address at 254; the field adds no stricter rule.
pub const MAX_EMAIL_LEN: usize = 254;

const INVALID_EMAIL: &str = "Enter an email address like name@example.com.";
const UNCONFIRMED: &str = "Confirm you want to subscribe.";
const REFUSED_EMAIL: &str = "That email address cannot be subscribed. Try another one.";

#[derive(Deserialize)]
pub struct Subscription {
    #[serde(default)]
    email: String,
    /// An unchecked HTML checkbox posts nothing at all, so absence is "no consent".
    #[serde(default)]
    consent: Option<String>,
}

/// Trimmed address, or the reason it is refused.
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
pub fn payload(email: &str) -> serde_json::Value {
    serde_json::json!({
        "email": email,
        "consent": true,
        "consent_at": chrono_now(),
        "source": "home",
    })
}

/// ISO-8601 UTC, seconds precision: PocketBase's `date` field expects that shape.
fn chrono_now() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    iso8601(now.as_secs())
}

/// Civil date from Unix seconds (Howard Hinnant's days-to-civil), so no date crate is needed.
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

/// An HTMX fragment with its own status: maud's `IntoResponse` always answers 200, and a 422 the
/// browser cannot see would hide a refusal.
fn fragment(status: StatusCode, markup: maud::Markup) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        markup.into_string(),
    )
        .into_response()
}

pub async fn handler(Form(subscription): Form<Subscription>) -> Response {
    accept(subscription, pocketbase_base()).await
}

/// The address the write goes to; env, so a deploy sets it once.
fn pocketbase_base() -> String {
    std::env::var("POCKETBASE_URL").unwrap_or_else(|_| "http://pocketbase:8090".into())
}

/// Validation, consent check and write for one submission. `base` is a parameter so a test can
/// point it at a stand-in instead of the environment.
async fn accept(subscription: Subscription, base: String) -> Response {
    let typed = subscription.email.clone();
    let email = match validate(&subscription.email) {
        Ok(email) => email,
        Err(message) => {
            return fragment(
                StatusCode::UNPROCESSABLE_ENTITY,
                subscribe_form::error(&typed, &message),
            )
        }
    };
    if subscription.consent.as_deref() != Some("on") {
        return fragment(
            StatusCode::UNPROCESSABLE_ENTITY,
            subscribe_form::error(&email, UNCONFIRMED),
        );
    }
    match post_record(&base, &email).await {
        Ok(()) => fragment(StatusCode::OK, subscribe_form::success(&email)),
        // The reason is logged, never shown: PocketBase errors can echo request bodies.
        Err(status) => {
            tracing::warn!("subscribe: PocketBase write failed with {status}");
            // A refused address (already on the list) is the visitor's to fix; anything else is ours.
            if status == StatusCode::UNPROCESSABLE_ENTITY {
                fragment(status, subscribe_form::error(&email, REFUSED_EMAIL))
            } else {
                fragment(StatusCode::BAD_GATEWAY, subscribe_form::unavailable(&email))
            }
        }
    }
}

/// POST one record. The collection's create rule allows a public create and nothing else, so no
/// admin token is involved and the browser never sees a credential.
async fn post_record(base: &str, email: &str) -> Result<(), StatusCode> {
    let response = reqwest::Client::new()
        .post(format!("{base}/api/collections/{COLLECTION}/records"))
        .header(header::CONTENT_TYPE, "application/json")
        .json(&payload(email))
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    // PocketBase refuses a duplicate unique e-mail, or a record its own validators reject, with
    // 400. That is the visitor's to fix (422), not an outage (502); the message names the address
    // rather than a reason, because the raw body must not reach the page. Order matters: a
    // catch-all guard first would swallow the 400.
    match response.status() {
        StatusCode::BAD_REQUEST => Err(StatusCode::UNPROCESSABLE_ENTITY),
        status if status.is_success() => Ok(()),
        status => Err(status),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::post;
    use axum::{Json, Router};
    use serde_json::Value;
    use std::sync::{Arc, Mutex};

    async fn body_of(response: Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    /// A PocketBase stand-in on an ephemeral port: records the body, answers with `status`.
    async fn stand_in(status: StatusCode) -> (String, Arc<Mutex<Vec<Value>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let recorder = seen.clone();
        let app = Router::new().route(
            "/api/collections/newsletter/records",
            post(move |Json(body): Json<Value>| {
                let recorder = recorder.clone();
                async move {
                    recorder.lock().unwrap().push(body);
                    (status, Json(serde_json::json!({ "id": "sub1" })))
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (format!("http://{addr}"), seen)
    }

    #[test]
    fn email_validation_table() {
        let cases = [
            ("", None),
            ("   ", None),
            ("no-at-sign", None),
            ("two@at@signs.com", None),
            ("@nolocal.com", None),
            ("nodomain@", None),
            ("no-dot@localhost", None),
            ("trailing@example.", None),
            ("double..dot@example.com", None),
            ("has space@example.com", None),
            ("name@example.com", Some("name@example.com")),
            ("  name@example.com  ", Some("name@example.com")),
        ];
        for (input, expected) in cases {
            assert_eq!(validate(input).ok().as_deref(), expected, "input {input:?}");
        }
        let long = format!("{}@example.com", "a".repeat(MAX_EMAIL_LEN));
        assert!(validate(&long).is_err(), "over-long address refused");
        // Exactly at the length cap, with the RFC's 64-byte local part: the last label is
        // whatever makes 64 + "@" + the two 62-byte labels + ".com" reach MAX_EMAIL_LEN.
        let label = "a".repeat(62);
        let rest = MAX_EMAIL_LEN - 64 - 1 - label.len() - 1 - label.len() - 1 - 4;
        assert_eq!(rest, 59, "the arithmetic above, not a guess");
        let domain = format!("{label}.{label}.{}.com", "a".repeat(rest));
        let longest = format!("{}@{domain}", "a".repeat(64));
        assert_eq!(longest.len(), MAX_EMAIL_LEN);
        assert!(validate(&longest).is_ok(), "an address at the cap is fine");
        let long_local = format!("{}@example.com", "a".repeat(65));
        assert!(validate(&long_local).is_err(), "local part over 64 bytes");
    }

    /// Posts the form through a router exactly as axum decodes it, so decoding is under test.
    async fn submit(base: String, email: &str, consent: Option<&str>) -> (StatusCode, String) {
        let body = match consent {
            Some(consent) => format!("email={}&consent={consent}", urlencode(email)),
            None => format!("email={}", urlencode(email)),
        };
        submit_raw(base, body).await
    }

    async fn submit_raw(base: String, body: String) -> (StatusCode, String) {
        use tower::ServiceExt;
        let app = Router::new().route(
            "/subscribe",
            post(move |form: Form<Subscription>| {
                let base = base.clone();
                async move { accept(form.0, base).await }
            }),
        );
        let request = axum::http::Request::builder()
            .method("POST")
            .uri("/subscribe")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(axum::body::Body::from(body))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        (response.status(), body_of(response).await)
    }

    fn urlencode(value: &str) -> String {
        value
            .bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    (b as char).to_string()
                }
                other => format!("%{other:02X}"),
            })
            .collect()
    }

    #[tokio::test]
    async fn a_valid_address_is_written_and_the_success_state_replaces_the_form() {
        let (base, seen) = stand_in(StatusCode::OK).await;
        let (status, body) = submit(base, "  name@example.com ", Some("on")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("id=\"subscribe-form\""), "{body}");
        assert!(
            body.contains("data-proto=\"footer.subscribe-success\""),
            "{body}"
        );
        assert!(body.contains("You're on the list."));
        assert!(
            body.contains("name@example.com"),
            "the address is shown back"
        );
        // The success fragment is a whole section: HTMX outer-swaps #subscribe-form with it.
        assert!(!body.contains("hx-post"), "no form left to resubmit");

        let sent = seen.lock().unwrap().clone();
        assert_eq!(sent.len(), 1);
        assert_eq!(
            sent[0]["email"], "name@example.com",
            "trimmed before writing"
        );
        assert_eq!(sent[0]["consent"], true);
    }

    #[tokio::test]
    async fn an_invalid_address_is_422_and_keeps_what_was_typed() {
        let (base, seen) = stand_in(StatusCode::OK).await;
        let (status, body) = submit(base, "not-an-email", Some("on")).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(seen.lock().unwrap().is_empty(), "nothing is written");
        assert!(body.contains("id=\"subscribe-error\""), "{body}");
        assert!(body.contains("value=\"not-an-email\""), "typed value kept");
        assert!(body.contains("aria-invalid=\"true\""));
        assert!(body.contains(INVALID_EMAIL));
    }

    #[tokio::test]
    async fn missing_consent_is_refused_before_any_write() {
        let (base, seen) = stand_in(StatusCode::OK).await;
        let (status, body) = submit(base, "name@example.com", None).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(seen.lock().unwrap().is_empty());
        assert!(body.contains(UNCONFIRMED), "{body}");
    }

    #[tokio::test]
    async fn an_unreachable_pocketbase_is_502_and_leaks_nothing() {
        // Port 1 refuses connections: the write cannot succeed.
        let (status, body) =
            submit("http://127.0.0.1:1".into(), "name@example.com", Some("on")).await;
        assert_eq!(status, StatusCode::BAD_GATEWAY);
        assert!(
            body.contains("id=\"subscribe-form\""),
            "the swap target id stays"
        );
        assert!(
            body.contains("data-proto=\"footer.subscribe-unavailable\""),
            "{body}"
        );
        assert!(body.contains("The list is unavailable right now. Try again in a moment."));
        for leak in ["127.0.0.1:1", "connect", "reqwest", "PocketBase"] {
            assert!(!body.contains(leak), "leaked {leak}: {body}");
        }
    }

    #[tokio::test]
    async fn a_pocketbase_refusal_is_422_not_502_and_the_raw_error_is_not_shown() {
        let (base, seen) = stand_in(StatusCode::BAD_REQUEST).await;
        let (status, body) = submit(base, "name@example.com", Some("on")).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(seen.lock().unwrap().len(), 1, "the write was attempted");
        assert!(body.contains("id=\"subscribe-error\""), "{body}");
        assert!(body.contains("cannot be subscribed"), "{body}");
        assert!(!body.contains("Failed to create record"), "{body}");
    }

    #[tokio::test]
    async fn a_pocketbase_outage_is_502() {
        let (base, _) = stand_in(StatusCode::INTERNAL_SERVER_ERROR).await;
        let (status, _) = submit(base, "name@example.com", Some("on")).await;
        assert_eq!(status, StatusCode::BAD_GATEWAY);
    }

    #[test]
    fn the_payload_records_consent_and_its_time() {
        let sent = payload("name@example.com");
        assert_eq!(sent["email"], "name@example.com");
        assert_eq!(sent["consent"], true);
        assert_eq!(sent["source"], "home");
        let stamp = sent["consent_at"].as_str().unwrap();
        assert_eq!(stamp.len(), 20, "{stamp}");
        assert!(stamp.ends_with('Z') && stamp.contains('T'), "{stamp}");
    }

    #[test]
    fn iso8601_matches_known_instants() {
        assert_eq!(iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso8601(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(iso8601(951_782_400), "2000-02-29T00:00:00Z");
    }
}
