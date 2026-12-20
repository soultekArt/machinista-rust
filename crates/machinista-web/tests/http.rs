//! Read-only library server contract (ticket 0159).

use std::path::PathBuf;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use machinista_core::Library;
use machinista_web::router;
use tower::ServiceExt;

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().expect("temp dir");
    let root = dir.path().join("library");
    let samples = root.join("samples");
    std::fs::create_dir_all(samples.join("Drums")).expect("samples");
    std::fs::write(
        samples.join("Drums/Kick.wav"),
        b"RIFF0000WAVEfmt-payload-0123456789",
    )
    .expect("wav");
    std::fs::write(samples.join("Drums/Loop.mp3"), b"ID3mp3-payload-0123456789").expect("mp3");
    std::fs::write(samples.join("notes.txt"), b"not audio").expect("txt");
    std::fs::write(samples.join(".hidden.wav"), b"hidden").expect("hidden");
    let outside = dir.path().join("secret.wav");
    std::fs::write(&outside, b"SECRET-AUDIO-BYTES").expect("outside");
    std::os::unix::fs::symlink(&outside, samples.join("link.wav")).expect("file symlink");
    let outside_dir = dir.path().join("outside_dir");
    std::fs::create_dir_all(&outside_dir).expect("outside dir");
    std::fs::write(outside_dir.join("leak.wav"), b"SECRET-DIR-BYTES").expect("outside file");
    std::os::unix::fs::symlink(&outside_dir, samples.join("LinkDir")).expect("dir symlink");

    let projects = root.join("projects");
    std::fs::create_dir_all(&projects).expect("projects");
    let minimal = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/project/minimal.json"),
    )
    .expect("minimal");
    std::fs::write(projects.join("PROJECT-0001.json"), &minimal).expect("project");
    std::fs::write(projects.join("current.json"), &minimal).expect("current");
    std::fs::write(projects.join("bad.json"), b"{}").expect("bad project");
    std::os::unix::fs::symlink(&outside, projects.join("PROJECT-0002.json"))
        .expect("project symlink");
    std::fs::write(projects.join("PROJECT-0009.json"), b"not json").expect("invalid project");

    let sounds = root.join("presets/Sounds/Warm Pad");
    std::fs::create_dir_all(&sounds).expect("preset dir");
    let preset = serde_json::json!({
        "format": "Machinista-preset",
        "version": 1,
        "kind": "SOUND",
        "name": "Warm Pad",
        "project": serde_json::from_str::<serde_json::Value>(&minimal).expect("minimal json"),
    });
    std::fs::write(
        sounds.join("Preset.json"),
        serde_json::to_string_pretty(&preset).expect("preset"),
    )
    .expect("preset file");
    let bad = root.join("presets/Sounds/Bad");
    std::fs::create_dir_all(&bad).expect("bad dir");
    std::fs::write(bad.join("Preset.json"), b"{not json").expect("bad preset");
    std::fs::write(
        root.join("presets/Sounds/link.sound"),
        br#"{"format":"Machinista-sound-link","id":"abc","unknown":true}"#,
    )
    .expect("sound link");
    let groups = root.join("presets/Groups");
    std::fs::create_dir_all(&groups).expect("groups");
    let group = root.join("presets/Groups/808 Kit");
    std::fs::create_dir_all(&group).expect("group dir");
    let group_preset = serde_json::json!({
        "format": "Machinista-preset",
        "version": 1,
        "kind": "GROUP",
        "name": "808 Kit",
        "project": serde_json::from_str::<serde_json::Value>(&minimal).expect("minimal json"),
    });
    std::fs::write(
        group.join("Preset.json"),
        serde_json::to_string_pretty(&group_preset).expect("group"),
    )
    .expect("group file");
    std::os::unix::fs::symlink(&outside_dir, root.join("presets/Escape")).expect("preset symlink");
    Fixture { _dir: dir, root }
}

async fn call(
    app: &axum::Router,
    method: Method,
    uri: &str,
    headers: &[(&str, &str)],
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut builder = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let response = app
        .clone()
        .oneshot(builder.body(Body::empty()).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes()
        .to_vec();
    (status, headers, bytes)
}

async fn get_json(app: &axum::Router, uri: &str) -> (StatusCode, serde_json::Value) {
    let (status, headers, bytes) = call(app, Method::GET, uri, &[]).await;
    assert_eq!(
        headers
            .get("cache-control")
            .and_then(|value| value.to_str().ok()),
        Some("no-store"),
        "{uri}"
    );
    let value: serde_json::Value =
        serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, value)
}

fn app(fixture: &Fixture) -> axum::Router {
    router(Library::new(&fixture.root))
}

#[tokio::test]
async fn page_has_every_design_id_once_and_embedded_assets() {
    let fixture = fixture();
    let app = app(&fixture);
    let (status, headers, bytes) = call(&app, Method::GET, "/", &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        headers
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("text/html"))
    );
    assert!(
        headers.get("content-security-policy").is_some(),
        "CSP missing"
    );
    let html = String::from_utf8(bytes).expect("html");
    for id in [
        "library",
        "library-header",
        "library-title",
        "library-status",
        "library-tabs",
        "library-samples",
        "library-projects",
        "library-presets",
        "library-footer",
    ] {
        assert_eq!(html.matches(&format!("id=\"{id}\"")).count(), 1, "{id}");
    }
    assert!(html.contains("data-library-api=\"true\""), "API mode flag");
    assert!(html.contains("/static/library.js"), "shared JS");
    assert!(
        html.contains("/static/tailwind.css?v=20261219"),
        "stylesheet"
    );
    assert!(
        html.contains("aria-label=\"Storage source\""),
        "visible source label"
    );
    assert!(
        html.contains("aria-label=\"Preset kind\""),
        "visible kind label"
    );
    assert!(
        !html.contains("SPEC/html/library.html"),
        "must not link prototype"
    );

    let (status, headers, css) =
        call(&app, Method::GET, "/static/tailwind.css?v=20261219", &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        headers
            .get("content-type")
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("text/css")
    );
    assert!(String::from_utf8_lossy(&css).contains(".mk-card"));
    let (status, _, js) = call(&app, Method::GET, "/static/library.js", &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(String::from_utf8_lossy(&js).contains("data-library-api"));
    let (status, headers, icon) = call(&app, Method::GET, "/static/icons/favicon.svg", &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get("content-type").unwrap(), "image/svg+xml");
    assert!(!icon.is_empty());
    let (status, _, _) = call(&app, Method::GET, "/static/unknown.css", &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn sources_list_and_audio_ranges_work() {
    let fixture = fixture();
    let app = app(&fixture);
    let (status, value) = get_json(&app, "/api/sources").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["sources"][0]["id"], "sd");
    assert_eq!(value["sources"][0]["read_only"], true);

    let (status, value) = get_json(&app, "/api/list?source=sd&path=Drums").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["count"], 2);
    assert_eq!(value["writable"], false);
    let names: Vec<&str> = value["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Kick.wav", "Loop.mp3"]);
    assert!(
        !String::from_utf8_lossy(&call(&app, Method::GET, "/api/list", &[]).await.2)
            .contains("/home/")
    );

    let (status, value) = get_json(&app, "/api/list").await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = value["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Drums"]);

    // Full file and byte range.
    let (status, headers, body) =
        call(&app, Method::GET, "/api/file?path=Drums%2FKick.wav", &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get("content-type").unwrap(), "audio/wav");
    assert_eq!(headers.get("accept-ranges").unwrap(), "bytes");
    let full = b"RIFF0000WAVEfmt-payload-0123456789";
    assert_eq!(body, full);
    assert_eq!(
        body.len().to_string(),
        headers.get("content-length").unwrap().to_str().unwrap()
    );
    let (status, headers, body) = call(
        &app,
        Method::GET,
        "/api/file?path=Drums%2FKick.wav&download=1",
        &[("range", "bytes=0-3")],
    )
    .await;
    assert_eq!(status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(body, b"RIFF");
    assert_eq!(
        headers.get("content-range").unwrap(),
        &format!("bytes 0-3/{}", full.len())
    );
    assert_eq!(headers.get("content-length").unwrap(), "4");
    assert!(
        headers
            .get("content-disposition")
            .unwrap()
            .to_str()
            .unwrap()
            .contains("Kick.wav")
    );
    let (status, _, _) = call(
        &app,
        Method::GET,
        "/api/file?path=Drums%2FKick.wav",
        &[("range", "bytes=99999-")],
    )
    .await;
    assert_eq!(status, StatusCode::RANGE_NOT_SATISFIABLE);
    let (status, _, _) = call(
        &app,
        Method::GET,
        "/api/file?path=Drums%2FKick.wav",
        &[("range", "bytes=0-1,3-4")],
    )
    .await;
    assert_eq!(status, StatusCode::RANGE_NOT_SATISFIABLE);
    let (status, headers, body) = call(
        &app,
        Method::GET,
        "/api/file?path=Drums%2FKick.wav",
        &[("range", "bytes=4-")],
    )
    .await;
    assert_eq!(status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(body, &full[4..]);
    assert_eq!(
        headers.get("content-range").unwrap(),
        &format!("bytes 4-{}/{}", full.len() - 1, full.len())
    );
    let (status, headers, _) =
        call(&app, Method::GET, "/api/file?path=Drums%2FLoop.mp3", &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get("content-type").unwrap(), "audio/mpeg");
    let (status, _, _) = call(&app, Method::GET, "/api/file?path=notes.txt", &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn projects_and_presets_list_and_download_without_paths() {
    let fixture = fixture();
    let app = app(&fixture);
    let (status, value) = get_json(&app, "/api/projects").await;
    assert_eq!(status, StatusCode::OK);
    let projects = value["projects"].as_array().expect("projects");
    let ids: Vec<&str> = projects
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, vec!["current.json", "PROJECT-0001.json"]);
    assert_eq!(projects[0]["current"], true);
    assert_eq!(projects[0]["name"], "UNTITLED");
    let text = serde_json::to_string(&value).unwrap();
    assert!(!text.contains(&fixture.root.display().to_string()));
    let text = serde_json::to_string(&projects[1]).unwrap();
    assert!(!text.contains("bad.json") && !text.contains("PROJECT-0009"));

    let (status, headers, body) = call(
        &app,
        Method::GET,
        "/api/projects/file?id=PROJECT-0001.json&format=json",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get("content-type").unwrap(),
        "application/json; charset=utf-8"
    );
    let downloaded: serde_json::Value = serde_json::from_slice(&body).expect("project json");
    assert_eq!(downloaded["name"], "UNTITLED");
    assert!(
        headers
            .get("content-disposition")
            .unwrap()
            .to_str()
            .unwrap()
            .contains("UNTITLED.json")
    );
    let (status, _, _) = call(
        &app,
        Method::GET,
        "/api/projects/file?id=PROJECT-0009.json&format=json",
        &[],
    )
    .await;
    assert!(status == StatusCode::UNPROCESSABLE_ENTITY || status == StatusCode::NOT_FOUND);
    let (status, _, _) = call(
        &app,
        Method::GET,
        "/api/projects/file?id=PROJECT-0001.json&format=zip",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, value) = get_json(&app, "/api/presets").await;
    assert_eq!(status, StatusCode::OK);
    let presets = value["presets"].as_array().expect("presets");
    let ids: Vec<&str> = presets
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert!(
        ids.contains(&"presets/Sounds/Warm Pad/Preset.json"),
        "{ids:?}"
    );
    assert!(ids.contains(&"presets/Sounds/link.sound"), "{ids:?}");
    assert!(
        ids.contains(&"presets/Groups/808 Kit/Preset.json"),
        "{ids:?}"
    );
    assert!(
        presets
            .iter()
            .any(|row| row["valid"] == false && row["name"] == "Bad")
    );
    assert!(
        !serde_json::to_string(&value)
            .unwrap()
            .contains(&fixture.root.display().to_string())
    );

    let (status, value) = get_json(&app, "/api/presets?kind=sound").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        value["presets"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["kind"] == "SOUND")
    );
    let (status, value) = get_json(&app, "/api/presets?kind=group").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["presets"].as_array().unwrap().len(), 1);
    let (status, _) = get_json(&app, "/api/presets?kind=other").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, headers, body) = call(
        &app,
        Method::GET,
        "/api/presets/file?id=presets%2FSounds%2FWarm%20Pad%2FPreset.json",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get("content-type").unwrap(),
        "application/json; charset=utf-8"
    );
    let preset: serde_json::Value = serde_json::from_slice(&body).expect("preset");
    assert_eq!(preset["name"], "Warm Pad");
    assert!(
        headers
            .get("content-disposition")
            .unwrap()
            .to_str()
            .unwrap()
            .contains("Warm Pad.json")
    );
    let (status, _, _) = call(
        &app,
        Method::GET,
        "/api/presets/file?id=presets%2FSounds%2Fmissing.sound",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, body) = call(
        &app,
        Method::GET,
        "/api/presets/file?id=presets%2FSounds%2Flink.sound",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(String::from_utf8_lossy(&body).contains("Machinista-sound-link"));
    let (status, _, _) = call(
        &app,
        Method::GET,
        "/api/presets/file?id=presets%2FSounds%2FBad%2FPreset.json",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn traversal_symlinks_and_mutating_methods_are_refused() {
    let fixture = fixture();
    let app = app(&fixture);
    for uri in [
        "/api/list?source=sd&path=..",
        "/api/list?source=sd&path=../outside",
        "/api/list?source=sd&path=/etc",
        "/api/list?source=sd&path=a%2F..%2Fb",
        "/api/list?source=sd&path=.hidden",
        "/api/list?source=sd&path=a%5Cb",
        "/api/file?path=..%2Fsecret.wav",
        "/api/file?path=%2Fetc%2Fpasswd",
        "/api/file?path=link.wav",
        "/api/file?path=LinkDir%2Fleak.wav",
        "/api/file?path=.hidden.wav",
        "/api/projects/file?id=..%2Fsecret.wav&format=json",
        "/api/projects/file?id=PROJECT-0002.json&format=json",
        "/api/projects/file?id=bad.json&format=json",
        "/api/presets/file?id=presets%2FEscape%2Fleak.wav",
        "/api/presets/file?id=presets%2FSounds%2F..%2F..%2Fsecret.wav",
        "/api/presets/file?id=secret.wav",
    ] {
        let (status, _, body) = call(&app, Method::GET, uri, &[]).await;
        assert!(
            status.is_client_error(),
            "{uri}: {status} {}",
            String::from_utf8_lossy(&body)
        );
        assert!(!body.windows(6).any(|window| window == b"SECRET"), "{uri}");
    }
    let (status, _, _) = call(&app, Method::GET, "/api/list?source=other", &[]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _, _) = call(&app, Method::GET, "/api/file?path=Drums", &[]).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let before = std::fs::read(fixture.root.join("samples/Drums/Kick.wav")).unwrap();
    for (method, uri) in [
        (Method::POST, "/api/list"),
        (Method::POST, "/api/file?path=Drums%2FKick.wav"),
        (
            Method::PUT,
            "/api/projects/file?id=PROJECT-0001.json&format=json",
        ),
        (Method::PATCH, "/api/presets"),
        (Method::DELETE, "/api/sources"),
        (Method::POST, "/api/upload"),
        (Method::GET, "/api/unknown"),
        (Method::GET, "/nope"),
    ] {
        let (status, _, _) = call(&app, method.clone(), uri, &[]).await;
        assert!(
            status == StatusCode::NOT_FOUND || status == StatusCode::METHOD_NOT_ALLOWED,
            "{method} {uri} -> {status}"
        );
    }
    assert_eq!(
        std::fs::read(fixture.root.join("samples/Drums/Kick.wav")).unwrap(),
        before
    );
}
