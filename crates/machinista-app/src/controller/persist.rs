//! Controller project persistence: atomic source saves, bounded autosave checkpoints and recovery.
//!
//! Checkpoints follow the original layout: `<project dir>/.autosave/<CURRENT|PROJECT-NNNN>.json`
//! holds `{"baseline": {"<file name>": <mtime_ns>}, "project": <document>}`. Explicit saves always
//! win; recovery only accepts a checkpoint whose baseline still matches the source file.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use machinista_core::ProjectDocument;
use serde_json::{Map, Value, json};

/// The raw file modification stamp used in autosave baselines (0 when absent).
pub fn file_stamp(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}

/// `.autosave` directory beside the project file (original `projects/.autosave`).
pub fn autosave_dir(project_path: &Path) -> PathBuf {
    project_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .join(".autosave")
}

/// Stable autosave identity: valid `PROJECT-NNNN` file_id, else `CURRENT`.
pub fn identity(project: &ProjectDocument) -> String {
    project
        .file_id
        .as_deref()
        .filter(|value| {
            value.strip_prefix("PROJECT-").is_some_and(|digits| {
                digits.len() == 4 && digits.chars().all(|character| character.is_ascii_digit())
            })
        })
        .unwrap_or("CURRENT")
        .to_owned()
}

/// Checkpoint path for the project's identity.
pub fn autosave_path(project_path: &Path, project: &ProjectDocument) -> PathBuf {
    autosave_dir(project_path).join(format!("{}.json", identity(project)))
}

fn atomic_write(path: &Path, text: &str) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let name = path
        .file_name()
        .ok_or_else(|| "output has no file name".to_owned())?
        .to_string_lossy();
    let temporary = path.with_file_name(format!("{name}.tmp"));
    let result = (|| -> Result<(), std::io::Error> {
        let mut file = File::create(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)?;
        if let Ok(directory) = File::open(parent) {
            let _ = directory.sync_all();
        }
        Ok(())
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(&temporary);
        return Err(error.to_string());
    }
    Ok(())
}

/// Write one bounded autosave checkpoint for `project` beside `project_path`.
pub fn write_autosave(project_path: &Path, project: &ProjectDocument) -> Result<PathBuf, String> {
    project
        .validate("the project")
        .map_err(|error| error.to_string())?;
    let file_name = project_path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "current.json".to_owned());
    let mut baseline = Map::new();
    baseline.insert(file_name, json!(file_stamp(project_path)));
    let project_value = serde_json::to_value(project).map_err(|error| error.to_string())?;
    let envelope = json!({ "baseline": baseline, "project": project_value });
    let mut text = serde_json::to_string_pretty(&envelope).map_err(|error| error.to_string())?;
    text.push('\n');
    let path = autosave_path(project_path, project);
    atomic_write(&path, &text)?;
    Ok(path)
}

/// Remove the project's checkpoint (explicit saves and clean cancellation).
pub fn clear_autosave(project_path: &Path, project: &ProjectDocument) {
    let _ = fs::remove_file(autosave_path(project_path, project));
}

/// Validate and return a recovery checkpoint when its baseline still matches the source file.
pub fn recover_project(project_path: &Path, loaded: &ProjectDocument) -> Option<ProjectDocument> {
    let path = autosave_path(project_path, loaded);
    let text = fs::read_to_string(path).ok()?;
    let envelope: Value = serde_json::from_str(&text).ok()?;
    let object = envelope.as_object()?;
    let baseline = object.get("baseline")?.as_object()?;
    let candidate_value = object.get("project")?.clone();
    if !candidate_value.is_object() {
        return None;
    }
    let file_name = project_path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "current.json".to_owned());
    let expected = file_stamp(project_path);
    if baseline.get(&file_name).and_then(Value::as_u64) != Some(expected) {
        return None;
    }
    let candidate: ProjectDocument = serde_json::from_value(candidate_value).ok()?;
    candidate.validate("the autosave checkpoint").ok()?;
    if identity(&candidate) != identity(loaded) {
        return None;
    }
    Some(candidate)
}

/// Count `PROJECT-NNNN.json` files in `projects_dir` (non-symlink regular files).
pub fn project_file_count(projects_dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(projects_dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let stem = name
                .strip_prefix("PROJECT-")
                .and_then(|rest| rest.strip_suffix(".json"));
            let valid = stem.is_some_and(|digits| {
                digits.len() == 4 && digits.chars().all(|character| character.is_ascii_digit())
            });
            valid
                && entry
                    .file_type()
                    .map(|kind| kind.is_file())
                    .unwrap_or(false)
        })
        .count()
}
