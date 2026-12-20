//! Preview-only app pages backed by native content: `/probe` from `SPEC/html/probe.html` and
//! `/library` through a same-origin proxy to the native read-only `machinista serve` server.

use axum::{
    body::Body,
    extract::State,
    http::{
        header::{
            ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE,
            CONTENT_TYPE, RANGE, X_CONTENT_TYPE_OPTIONS,
        },
        HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri,
    },
    response::{Html, IntoResponse, Response},
};
use std::time::Duration;

use super::PreviewConfig;

/// Keeps content clear of the fixed 72px app header on pages that do not reserve it themselves.
pub const HEADER_SPACER: &str = r#"<div class="h-[72px]" aria-hidden="true"></div>"#;

const PAGE_CSP: &str = "default-src 'self'; style-src 'self'; script-src 'self'; img-src 'self' data:; media-src 'self'; connect-src 'self'; frame-ancestors 'self'; base-uri 'none'";

fn upstream_client() -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .ok()
}

fn library_unavailable() -> Response {
    let bar = crate::layout::header_html("library");
    let body = format!(
        r##"<!DOCTYPE html>
<html lang="en" data-type="software" data-radius="soft" data-buttons="solid" data-motion>
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <meta name="theme-color" content="#171513">
  <title>Library unavailable | Machinista Rust</title>
  <link rel="stylesheet" href="/static/tailwind.css">
  <link rel="stylesheet" href="/static/motion.css">
</head>
<body class="mk-page flex min-h-screen flex-col bg-mk-ground text-mk-text antialiased">
  {bar}{HEADER_SPACER}
  <main id="main-content" class="mk-wrap wrap flex flex-1 flex-col gap-4 py-16">
    <p class="font-code text-[11px] uppercase tracking-[0.16em] text-mk-muted">Machinista · local files</p>
    <h1 class="text-3xl font-semibold tracking-[-0.02em]">Library server unavailable</h1>
    <p class="max-w-[58ch] text-base leading-7 text-mk-muted">The review app could not reach the native read-only library server. Start the preview stack so <code class="font-code text-sm text-mk-text">machinista serve</code> runs on its loopback port, then reload this page.</p>
    <pre class="mt-2 max-w-full overflow-x-auto rounded border border-mk-line bg-mk-surface p-4 font-code text-[12px] text-mk-text">$ ./scripts/dev-stack.sh
$ machinista serve --port 8081 --root fixtures/library</pre>
  </main>
</body>
</html>"##
    );
    (
        StatusCode::SERVICE_UNAVAILABLE,
        [
            (CONTENT_TYPE, "text/html; charset=utf-8"),
            (CACHE_CONTROL, "no-store"),
            (X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        body,
    )
        .into_response()
}

/// Insert the shared app bar above the native library page's own header.
pub fn inject_library_header(html: &str, bar: &str) -> String {
    let insertion = format!("{bar}{HEADER_SPACER}");
    if let Some(body) = html.find("<body") {
        if let Some(end) = html[body..].find('>') {
            let at = body + end + 1;
            let mut out = String::with_capacity(html.len() + insertion.len());
            out.push_str(&html[..at]);
            out.push_str(&insertion);
            out.push_str(&html[at..]);
            return out;
        }
    }
    format!("{insertion}{html}")
}

/// Replace the probe prototype's own fixed header with the shared app bar.
pub fn replace_probe_header(html: &str, bar: &str) -> String {
    if let Some(start) = html.find("<header") {
        if let Some(end_rel) = html[start..].find("</header>") {
            let end = start + end_rel + "</header>".len();
            let mut out = String::with_capacity(html.len() + bar.len());
            out.push_str(&html[..start]);
            out.push_str(bar);
            out.push_str(&html[end..]);
            return out;
        }
    }
    inject_library_header(html, bar)
}

pub async fn probe_page(State(cfg): State<PreviewConfig>) -> Response {
    match super::find_prototype(&cfg.html_dirs, "probe").await {
        Some(html) => {
            let bar = crate::layout::header_html("probe");
            let body = replace_probe_header(&html, &bar);
            let mut response = Html(body).into_response();
            let headers = response.headers_mut();
            headers.insert(
                CONTENT_TYPE,
                HeaderValue::from_static("text/html; charset=utf-8"),
            );
            headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
            headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
            response
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

pub async fn library_page(State(cfg): State<PreviewConfig>) -> Response {
    let Some(client) = upstream_client() else {
        return library_unavailable();
    };
    let url = format!("{}/", cfg.serve_url.trim_end_matches('/'));
    let upstream = match client.get(&url).send().await {
        Ok(response) if response.status().is_success() => response,
        _ => return library_unavailable(),
    };
    let html = match upstream.text().await {
        Ok(html) => html,
        Err(_) => return library_unavailable(),
    };
    let bar = crate::layout::header_html("library");
    let body = inject_library_header(&html, &bar);
    let mut response = Html(body).into_response();
    let headers = response.headers_mut();
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(
        "content-security-policy",
        HeaderValue::from_str(PAGE_CSP)
            .unwrap_or_else(|_| HeaderValue::from_static("default-src 'self'")),
    );
    response
}

fn proxy_error(status: StatusCode, message: &'static str) -> Response {
    let body = serde_json::json!({ "error": message }).to_string();
    (
        status,
        [
            (CONTENT_TYPE, "application/json"),
            (CACHE_CONTROL, "no-store"),
            (X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        body,
    )
        .into_response()
}

pub async fn api_proxy(
    State(cfg): State<PreviewConfig>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return proxy_error(StatusCode::METHOD_NOT_ALLOWED, "read-only library proxy");
    }
    let Some(client) = upstream_client() else {
        return proxy_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "library server unavailable",
        );
    };
    let path_and_query = uri
        .path_and_query()
        .map(|value| value.as_str())
        .unwrap_or(uri.path());
    let url = format!("{}{}", cfg.serve_url.trim_end_matches('/'), path_and_query);
    let mut request = client.request(method.clone(), url);
    for name in [
        RANGE,
        HeaderName::from_static("if-range"),
        HeaderName::from_static("accept"),
    ] {
        if let Some(value) = headers.get(&name) {
            request = request.header(name, value);
        }
    }
    let upstream = match request.send().await {
        Ok(response) => response,
        Err(_) => {
            return proxy_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "library server unavailable",
            )
        }
    };
    let status = StatusCode::from_u16(upstream.status().as_u16())
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let upstream_headers = upstream.headers().clone();
    let bytes = if method == Method::HEAD {
        Vec::new()
    } else {
        match upstream.bytes().await {
            Ok(bytes) => bytes.to_vec(),
            Err(_) => {
                return proxy_error(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "library server unavailable",
                )
            }
        }
    };
    let mut response = Response::new(Body::from(bytes));
    *response.status_mut() = status;
    let out = response.headers_mut();
    for name in [
        CONTENT_TYPE,
        CONTENT_LENGTH,
        CONTENT_RANGE,
        ACCEPT_RANGES,
        CONTENT_DISPOSITION,
        CACHE_CONTROL,
        X_CONTENT_TYPE_OPTIONS,
    ] {
        if let Some(value) = upstream_headers.get(&name) {
            out.insert(name, value.clone());
        }
    }
    if !out.contains_key(CACHE_CONTROL) && status != StatusCode::OK {
        out.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preview::router_with;
    use axum::http::Request;
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;

    fn config(base: &str) -> PreviewConfig {
        PreviewConfig {
            html_dirs: Vec::new(),
            pocketbase_url: "http://127.0.0.1:9".to_string(),
            pocketbase_token: None,
            serve_url: base.to_string(),
        }
    }

    async fn body_text(response: Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[test]
    fn library_page_gets_the_shared_bar_above_its_own_header() {
        let bar = crate::layout::header_html("library");
        let html = inject_library_header(
            "<!DOCTYPE html><html><body id=\"library\"><header id=\"library-header\">lib</header></body></html>",
            &bar,
        );
        assert_eq!(html.matches(r#"id="app-header""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"id="app-nav""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"aria-current="page""#).count(), 1, "{html}");
        assert!(html.contains(r#"data-proto="layout.nav""#), "{html}");
        assert!(html.contains(r#"id="library-header""#), "{html}");
        assert!(html.find(r#"id="app-header""#) < html.find(r#"id="library-header""#));
        assert!(html.contains("h-[72px]"), "{html}");
    }

    #[test]
    fn probe_page_replaces_its_own_header_with_the_shared_bar() {
        let bar = crate::layout::header_html("probe");
        let html = replace_probe_header(
            "<html><body><header><a href=\"#probe\">old probe header</a></header><main id=\"probe\">content</main></body></html>",
            &bar,
        );
        assert!(!html.contains("old probe header"), "{html}");
        assert_eq!(html.matches("<header").count(), 1, "{html}");
        assert!(html.contains(r#"id="app-header""#), "{html}");
        assert!(html.contains(r#"id="probe""#), "{html}");
        assert!(html.contains(r#"aria-current="page""#), "{html}");
    }

    #[tokio::test]
    async fn the_proxy_forwards_library_pages_api_queries_ranges_and_refuses_writes() {
        let captured = Arc::new(Mutex::new(Vec::<(String, String, Option<String>)>::new()));
        let sink = captured.clone();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let upstream = axum::Router::new()
            .fallback(move |request: Request<Body>| {
                let sink = sink.clone();
                async move {
                    let method = request.method().to_string();
                    let path = request.uri().path_and_query().map(|v| v.as_str()).unwrap_or("").to_string();
                    let range = request.headers().get(RANGE).and_then(|v| v.to_str().ok()).map(str::to_string);
                    sink.lock().unwrap().push((method.clone(), path.clone(), range.clone()));
                    if path == "/" {
                        return Html("<!DOCTYPE html><html><body id=\"library\"><header id=\"library-header\">native</header></body></html>").into_response();
                    }
                    if path.starts_with("/api/file") {
                        let body = if range.is_some() { b"abcd".as_slice() } else { b"abcdef".as_slice() };
                        return (
                            if range.is_some() { StatusCode::PARTIAL_CONTENT } else { StatusCode::OK },
                            [
                                (CONTENT_TYPE, "audio/wav"),
                                (ACCEPT_RANGES, "bytes"),
                                (CONTENT_RANGE, "bytes 0-3/6"),
                                (CACHE_CONTROL, "no-store"),
                            ],
                            body.to_vec(),
                        ).into_response();
                    }
                    if path.starts_with("/api/list") {
                        return (
                            StatusCode::OK,
                            [(CONTENT_TYPE, "application/json"), (CACHE_CONTROL, "no-store")],
                            r#"{"entries":[{"name":"Drums","folder":true}]}"#,
                        ).into_response();
                    }
                    StatusCode::NOT_FOUND.into_response()
                }
            });
        tokio::spawn(async move {
            let _ = axum::serve(listener, upstream).await;
        });
        let app = router_with(config(&format!("http://{address}")));
        let call = |request: Request<Body>| {
            let app = app.clone();
            async move { app.oneshot(request).await.unwrap() }
        };

        let library = call(
            Request::builder()
                .uri("/library")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(library.status(), StatusCode::OK);
        let html = body_text(library).await;
        assert!(html.contains(r#"id="app-nav""#), "{html}");
        assert!(html.contains("native"), "{html}");

        let list = call(
            Request::builder()
                .uri("/api/list?source=sd&path=Drums")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(list.status(), StatusCode::OK);
        assert_eq!(list.headers().get(CACHE_CONTROL).unwrap(), "no-store");
        assert!(body_text(list).await.contains("Drums"));

        let file = call(
            Request::builder()
                .uri("/api/file?path=a.wav")
                .header(RANGE, "bytes=0-3")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(file.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(file.headers().get(CONTENT_RANGE).unwrap(), "bytes 0-3/6");
        assert_eq!(file.headers().get(ACCEPT_RANGES).unwrap(), "bytes");
        assert_eq!(file.headers().get(CONTENT_TYPE).unwrap(), "audio/wav");

        let before = captured.lock().unwrap().len();
        let write = call(
            Request::builder()
                .method("POST")
                .uri("/api/list")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(write.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(captured.lock().unwrap().len(), before);

        let seen = captured.lock().unwrap().clone();
        assert!(seen
            .iter()
            .any(|(m, p, r)| m == "GET" && p == "/api/list?source=sd&path=Drums" && r.is_none()));
        assert!(seen.iter().any(|(m, p, r)| m == "GET"
            && p == "/api/file?path=a.wav"
            && r.as_deref() == Some("bytes=0-3")));

        let down = router_with(config("http://127.0.0.1:9"))
            .oneshot(
                Request::builder()
                    .uri("/library")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(down.status(), StatusCode::SERVICE_UNAVAILABLE);
        let text = body_text(down).await;
        assert!(text.contains("Library server unavailable"), "{text}");
        assert!(text.contains(r#"id="app-nav""#), "{text}");
        assert!(!text.contains("127.0.0.1:9"), "{text}");
    }

    #[tokio::test]
    async fn probe_route_serves_the_shared_bar_and_keeps_the_probe_body() {
        let base = std::env::temp_dir().join(format!("web-probe-page-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(
            base.join("probe.html"),
            "<!DOCTYPE html><html><body><header><a>old</a></header><main id=\"probe\">probe content</main></body></html>",
        )
        .unwrap();
        let mut cfg = config("http://127.0.0.1:9");
        cfg.html_dirs = vec![base.clone()];
        let response = router_with(cfg)
            .oneshot(
                Request::builder()
                    .uri("/probe")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let text = body_text(response).await;
        assert!(text.contains(r#"id="app-nav""#), "{text}");
        assert!(text.contains(r#"id="probe""#), "{text}");
        assert!(!text.contains(">old<"), "{text}");
        let _ = std::fs::remove_dir_all(base);
    }
}
