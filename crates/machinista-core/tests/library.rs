//! Library root, relative assets and preset documents (ticket 0151).

use std::path::Path;

use machinista_core::{
    AssetError, Library, PresetDocument, PresetKind, ProjectDocument, safe_relative,
};

fn library() -> (tempfile::TempDir, Library) {
    let directory = tempfile::tempdir().expect("temp dir");
    let library = Library::new(directory.path());
    (directory, library)
}

#[test]
fn safe_relative_rejects_escapes_and_hidden_names() {
    assert_eq!(safe_relative("").expect("root"), Vec::<String>::new());
    assert_eq!(safe_relative("Drums/Kicks").expect("valid").len(), 2);
    for bad in [
        "/etc", "../x", "a/../b", "a//b", ".hidden", "a/.b", "a\\b", "a\0b", "a\nb",
    ] {
        assert!(
            matches!(safe_relative(bad), Err(AssetError::InvalidPath(_))),
            "{bad}"
        );
    }
}

#[test]
fn samples_list_folders_first_and_skip_symlinks_and_other_files() {
    let (dir, library) = library();
    let samples = dir.path().join("samples");
    std::fs::create_dir_all(samples.join("Drums")).expect("dirs");
    std::fs::write(samples.join("b.wav"), b"RIFF").expect("wav");
    std::fs::write(samples.join("a.MP3"), b"ID3").expect("mp3");
    std::fs::write(samples.join("notes.txt"), b"no").expect("txt");
    std::fs::write(samples.join(".hidden.wav"), b"no").expect("hidden");
    let outside = dir.path().join("outside.wav");
    std::fs::write(&outside, b"no").expect("outside");
    std::os::unix::fs::symlink(&outside, samples.join("link.wav")).expect("symlink");
    let rows = library.list_samples("").expect("list");
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, vec!["Drums", "a.MP3", "b.wav"]);
    assert!(rows[0].folder);
    assert!(!rows[1].folder && rows[1].name == "a.MP3");
    assert!(library.list_samples("../outside").is_err());
    assert!(matches!(
        library.sample_file("link.wav"),
        Err(AssetError::InvalidPath(_))
    ));
    assert!(matches!(
        library.sample_file(".hidden.wav"),
        Err(AssetError::InvalidPath(_))
    ));
    assert_eq!(
        library.sample_file("b.wav").expect("exists"),
        samples.join("b.wav")
    );
}

#[test]
fn relative_project_assets_resolve_without_rewriting_the_document() {
    let (dir, library) = library();
    let project_dir = dir.path().join("projects");
    std::fs::create_dir_all(dir.path().join("samples")).expect("samples");
    std::fs::create_dir_all(&project_dir).expect("projects");
    std::fs::write(dir.path().join("samples/foo.wav"), b"WAV").expect("sample");
    let path = project_dir.join("p.json");
    let original = std::fs::read_to_string("../../fixtures/project/rich.json").expect("rich");
    assert!(original.contains("samples/pad1-440.wav"));
    // The rich fixture's stored path resolves relative to the project folder, not the cwd.
    assert_eq!(
        machinista_core::resolve_project_asset(&project_dir, "samples/pad1-440.wav"),
        project_dir.join("samples/pad1-440.wav")
    );
    assert_eq!(
        library
            .resolve_project_sample(&path, "../samples/foo.wav")
            .expect("exists"),
        dir.path().join("samples/foo.wav")
    );
    let missing = library
        .resolve_project_sample(&path, "../samples/nope.wav")
        .expect_err("missing");
    assert!(missing.to_string().contains("nope.wav"));
    let text = original.clone();
    let document = ProjectDocument::from_json(&text, "rich").expect("valid");
    assert_eq!(
        document.groups[0].pads[0].sample_path(),
        Some("samples/pad1-440.wav")
    );
    let saved: serde_json::Value =
        serde_json::from_str(&document.to_json().expect("save")).expect("json");
    assert_eq!(
        saved["groups"][0]["pads"][0]["sample"],
        "samples/pad1-440.wav"
    );
}

#[test]
fn presets_save_round_trip_and_list() {
    let (dir, library) = library();
    let text = std::fs::read_to_string("../../fixtures/project/rich.json").expect("rich");
    let project = ProjectDocument::from_json(&text, "rich").expect("valid");
    let preset = PresetDocument {
        format: "Machinista-preset".to_owned(),
        version: 1,
        kind: PresetKind::Sound,
        name: "Warm Pad".to_owned(),
        project: project.clone(),
        extra: serde_json::Map::new(),
    };
    let path = library.save_preset(&preset).expect("save preset");
    assert!(path.ends_with("presets/Sounds/Warm Pad/Preset.json"));
    let loaded = PresetDocument::load(&path).expect("reload");
    assert_eq!(loaded, preset);
    // Existing preset folders are not overwritten.
    assert!(library.save_preset(&preset).is_err());
    // A malformed preset is listed as invalid rather than panicking.
    let bad = dir.path().join("presets/Sounds/Bad/Preset.json");
    std::fs::create_dir_all(bad.parent().expect("parent")).expect("dir");
    std::fs::write(&bad, "{not json").expect("bad");
    let sound_link = dir.path().join("presets/Sounds/link.sound");
    std::fs::write(
        &sound_link,
        r#"{"format":"Machinista-sound-link","id":"abc","unknown":true}"#,
    )
    .expect("link");
    let entries = library.list_presets();
    assert!(
        entries
            .iter()
            .any(|entry| entry.valid && entry.detail == "Warm Pad")
    );
    assert!(
        entries
            .iter()
            .any(|entry| !entry.valid && entry.name == "Bad")
    );
    assert!(
        entries
            .iter()
            .any(|entry| entry.valid && entry.name == "link.sound")
    );
}

#[test]
fn preset_assets_resolve_relative_to_the_preset_folder() {
    let (_dir, library) = library();
    let text = std::fs::read_to_string("../../fixtures/project/rich.json").expect("rich");
    let project = ProjectDocument::from_json(&text, "rich").expect("valid");
    let preset = PresetDocument {
        format: "Machinista-preset".to_owned(),
        version: 1,
        kind: PresetKind::Group,
        name: "My Group".to_owned(),
        project,
        extra: serde_json::Map::new(),
    };
    let path = library.save_preset(&preset).expect("save");
    let preset_dir = path.parent().expect("dir");
    assert!(preset.resolved_project(preset_dir).is_err());
    std::fs::create_dir_all(preset_dir.join("samples")).expect("samples");
    std::fs::write(preset_dir.join("samples/pad1-440.wav"), b"WAV").expect("sample");
    let resolved = preset.resolved_project(preset_dir).expect("resolved");
    let sample = resolved.groups[0].pads[0].sample_path().expect("sample");
    assert!(Path::new(sample).is_absolute());
    assert!(Path::new(sample).ends_with("samples/pad1-440.wav"));
}
