//! Lossless `schema_version: 1` project documents (ticket 0144).
//!
//! The MVP does not model the whole song yet (Milestone 2 does). It reads the original format into
//! a typed header and keeps every other field - groups, pads, patterns, plug-ins, automation and
//! unknown keys - as JSON, so a load/save round-trip never destroys data. Validation mirrors the
//! top-level limits in the oracle's `app/model.py::validate_project`.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value};
use thiserror::Error;

/// The only schema this MVP reads and writes.
pub const SCHEMA_VERSION: u32 = 1;

/// A project document that preserves every field it does not model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectDocument {
    /// The format version; must be 1.
    pub schema_version: u32,
    /// The project name, 1-32 characters.
    pub name: String,
    /// Tempo in beats per minute, 40-240; the JSON number form is preserved.
    pub tempo: Number,
    /// Everything else, preserved verbatim.
    #[serde(flatten)]
    extra: Map<String, Value>,
}

impl ProjectDocument {
    /// Parse and validate a JSON document.
    pub fn from_json(text: &str, source: &str) -> Result<ProjectDocument, ProjectError> {
        let value: Value = serde_json::from_str(text).map_err(|error| ProjectError::Json {
            name: source.to_owned(),
            message: error.to_string(),
        })?;
        let document: ProjectDocument =
            serde_json::from_value(value).map_err(|error| ProjectError::Json {
                name: source.to_owned(),
                message: error.to_string(),
            })?;
        document.validate(source)?;
        Ok(document)
    }

    /// Read and validate a project file.
    pub fn load(path: &Path) -> Result<ProjectDocument, ProjectError> {
        let text = fs::read_to_string(path).map_err(|source| ProjectError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        ProjectDocument::from_json(&text, &path.display().to_string())
    }

    /// Serialize with the original format's indentation and a trailing newline.
    pub fn to_json(&self) -> Result<String, ProjectError> {
        let mut text = serde_json::to_string_pretty(self).map_err(|error| ProjectError::Json {
            name: "the project".to_owned(),
            message: error.to_string(),
        })?;
        text.push('\n');
        Ok(text)
    }

    /// Write the document atomically (temp, fsync, rename, directory fsync).
    pub fn save(&self, path: &Path) -> Result<(), ProjectError> {
        let text = self.to_json()?;
        save_atomic(path, &text)
    }

    /// Validate the top-level and bank shape.
    pub fn validate(&self, source: &str) -> Result<(), ProjectError> {
        let invalid = |field: &'static str, message: &str| ProjectError::Invalid {
            name: source.to_owned(),
            field,
            message: message.to_owned(),
        };
        if self.schema_version != SCHEMA_VERSION {
            return Err(invalid(
                "schema_version",
                "only schema_version 1 is supported",
            ));
        }
        let Some(tempo) = self.tempo.as_f64() else {
            return Err(invalid("tempo", "must be a number"));
        };
        if !tempo.is_finite() || !(40.0..=240.0).contains(&tempo) {
            return Err(invalid("tempo", "must be between 40 and 240"));
        }
        if !valid_name(&self.name) {
            return Err(invalid(
                "name",
                "must be 1-32 characters of A-Z, a-z, 0-9, space, underscore or dash",
            ));
        }
        let groups = self
            .extra
            .get("groups")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("groups", "must be an array"))?;
        if !(8..=16).contains(&groups.len()) {
            return Err(invalid("groups", "must hold 8-16 groups"));
        }
        let scenes = self
            .extra
            .get("scenes")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("scenes", "must be an array"))?;
        if !(16..=1_024).contains(&scenes.len()) {
            return Err(invalid("scenes", "must hold 16-1024 scenes"));
        }
        for (index, scene) in scenes.iter().enumerate() {
            let Some(slots) = scene.as_array() else {
                return Err(invalid(
                    "scenes",
                    &format!("scene {index} must be an array"),
                ));
            };
            if slots.len() != groups.len() {
                return Err(invalid(
                    "scenes",
                    &format!("scene {index} must hold one entry per group"),
                ));
            }
        }
        for (index, group) in groups.iter().enumerate() {
            let Some(pads) = group.get("pads").and_then(Value::as_array) else {
                return Err(invalid(
                    "groups",
                    &format!("group {index} must have a pads array"),
                ));
            };
            if pads.len() != 16 {
                return Err(invalid(
                    "groups",
                    &format!("group {index} must have 16 pads"),
                ));
            }
            let Some(patterns) = group.get("patterns").and_then(Value::as_array) else {
                return Err(invalid(
                    "groups",
                    &format!("group {index} must have a patterns array"),
                ));
            };
            if !(16..=1_024).contains(&patterns.len()) {
                return Err(invalid(
                    "groups",
                    &format!("group {index} must have 16-1024 patterns"),
                ));
            }
        }
        if let Some(song) = self.extra.get("song") {
            let song = song
                .as_array()
                .ok_or_else(|| invalid("song", "must be an array"))?;
            if song.len() > 1_024 {
                return Err(invalid("song", "must hold at most 1024 scenes"));
            }
            for (index, scene) in song.iter().enumerate() {
                let Some(scene) = scene.as_u64() else {
                    return Err(invalid(
                        "song",
                        &format!("song entry {index} must be an integer scene index"),
                    ));
                };
                if scene as usize >= scenes.len() {
                    return Err(invalid(
                        "song",
                        &format!("song entry {index} points beyond the scenes"),
                    ));
                }
            }
        }
        if let Some(file_id) = self.extra.get("file_id") {
            let Some(file_id) = file_id.as_str() else {
                return Err(invalid("file_id", "must be a string"));
            };
            if !valid_file_id(file_id) {
                return Err(invalid("file_id", "must look like PROJECT-0001"));
            }
        }
        Ok(())
    }

    /// The fields the MVP does not model, preserved verbatim.
    pub fn extra(&self) -> &Map<String, Value> {
        &self.extra
    }

    /// How many top-level fields are preserved unmodelled.
    pub fn preserved_fields(&self) -> usize {
        self.extra.len()
    }

    /// The groups array.
    pub fn groups(&self) -> Option<&Vec<Value>> {
        self.extra.get("groups").and_then(Value::as_array)
    }

    /// The scenes array.
    pub fn scenes(&self) -> Option<&Vec<Value>> {
        self.extra.get("scenes").and_then(Value::as_array)
    }

    /// The song array.
    pub fn song(&self) -> Option<&Vec<Value>> {
        self.extra.get("song").and_then(Value::as_array)
    }
}

/// Why a project could not be read, validated or written.
#[derive(Debug, Error)]
pub enum ProjectError {
    /// The file could not be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// The file that failed.
        path: PathBuf,
        /// The OS error.
        #[source]
        source: std::io::Error,
    },
    /// The file could not be written.
    #[error("cannot write {path}: {source}")]
    Write {
        /// The file that failed.
        path: PathBuf,
        /// The OS error.
        #[source]
        source: std::io::Error,
    },
    /// The text is not valid JSON or not the documented shape.
    #[error("{name} is not a project document: {message}")]
    Json {
        /// The file name or label.
        name: String,
        /// Serde's message.
        message: String,
    },
    /// A value is outside the documented limits.
    #[error("{name}: {field} {message}")]
    Invalid {
        /// The file name or label.
        name: String,
        /// The field that failed.
        field: &'static str,
        /// What the value should be.
        message: String,
    },
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, ' ' | '_' | '-')
        })
}

fn valid_file_id(file_id: &str) -> bool {
    file_id.strip_prefix("PROJECT-").is_some_and(|digits| {
        digits.len() == 4 && digits.chars().all(|digit| digit.is_ascii_digit())
    })
}

fn save_atomic(path: &Path, text: &str) -> Result<(), ProjectError> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    if let Some(parent) = parent {
        fs::create_dir_all(parent).map_err(|source| ProjectError::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    let file_name = path.file_name().ok_or_else(|| ProjectError::Write {
        path: path.to_path_buf(),
        source: std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "the output path has no file name",
        ),
    })?;
    let temporary = path.with_file_name(format!("{}.tmp", file_name.to_string_lossy()));
    let result = (|| -> Result<(), std::io::Error> {
        let mut file = File::create(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)?;
        if let Some(parent) = parent
            && let Ok(directory) = File::open(parent)
        {
            directory.sync_all()?;
        }
        Ok(())
    })();
    if let Err(source) = result {
        let _ = fs::remove_file(&temporary);
        return Err(ProjectError::Write {
            path: path.to_path_buf(),
            source,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn minimal() -> Value {
        let pads: Vec<Value> = (0..16)
            .map(|_| {
                serde_json::json!({
                    "sample": null,
                    "start": 0,
                    "end": 0,
                    "gain": 80,
                    "mute": false,
                    "solo": false
                })
            })
            .collect();
        let patterns: Vec<Value> = (0..16)
            .map(|_| {
                Value::Array(
                    (0..16)
                        .map(|_| Value::Array(vec![Value::Bool(false)]))
                        .collect(),
                )
            })
            .collect();
        let groups: Vec<Value> = (0..8)
            .map(|_| serde_json::json!({ "pads": pads, "patterns": patterns }))
            .collect();
        let scenes: Vec<Value> = (0..16)
            .map(|_| Value::Array(vec![Value::Null; 8]))
            .collect();
        serde_json::json!({
            "schema_version": 1,
            "name": "UNTITLED",
            "tempo": 120.0,
            "groups": groups,
            "scenes": scenes,
            "song": []
        })
    }

    #[test]
    fn a_minimal_document_round_trips() {
        let value = minimal();
        let text = serde_json::to_string(&value).expect("json");
        let document = ProjectDocument::from_json(&text, "test").expect("valid");
        assert_eq!(document.schema_version, 1);
        assert_eq!(document.name, "UNTITLED");
        assert_eq!(document.tempo.as_f64(), Some(120.0));
        assert_eq!(document.preserved_fields(), 3);
        let saved = document.to_json().expect("save");
        let reloaded = ProjectDocument::from_json(&saved, "test").expect("reload");
        assert_eq!(document, reloaded);
    }

    #[test]
    fn unknown_fields_are_preserved() {
        let mut value = minimal();
        value["unknown_top"] = serde_json::json!({ "nested": [1, 2, 3] });
        value["groups"][0]["unknown_group"] = serde_json::json!("keep me");
        value["groups"][0]["pads"][0]["unknown_pad"] = serde_json::json!(42);
        let text = serde_json::to_string(&value).expect("json");
        let document = ProjectDocument::from_json(&text, "test").expect("valid");
        let saved = document.to_json().expect("save");
        let saved_value: Value = serde_json::from_str(&saved).expect("json");
        assert_eq!(saved_value["unknown_top"], value["unknown_top"]);
        assert_eq!(saved_value["groups"][0]["unknown_group"], "keep me");
        assert_eq!(saved_value["groups"][0]["pads"][0]["unknown_pad"], 42);
    }

    #[test]
    fn an_integer_tempo_stays_an_integer() {
        let mut value = minimal();
        value["tempo"] = json!(120);
        let document = ProjectDocument::from_json(&value.to_string(), "test").expect("valid");
        let saved: Value = serde_json::from_str(&document.to_json().expect("save")).expect("json");
        assert!(saved["tempo"].is_i64(), "{}", saved["tempo"]);
        assert_eq!(saved["tempo"], 120);
    }

    #[test]
    fn invalid_top_level_values_name_the_field() {
        for (mutate, field) in [
            (
                Box::new(|value: &mut Value| value["schema_version"] = json!(2))
                    as Box<dyn Fn(&mut Value)>,
                "schema_version",
            ),
            (
                Box::new(|value: &mut Value| value["tempo"] = json!(300)),
                "tempo",
            ),
            (
                Box::new(|value: &mut Value| value["name"] = json!("")),
                "name",
            ),
            (
                Box::new(|value: &mut Value| value["song"] = json!([99])),
                "song",
            ),
        ] {
            let mut value = minimal();
            mutate(&mut value);
            let error =
                ProjectDocument::from_json(&value.to_string(), "test").expect_err("invalid");
            assert!(error.to_string().contains(field), "{error}");
        }
    }

    #[test]
    fn a_save_is_atomic_and_leaves_no_temp_file() {
        let directory = tempfile::tempdir().expect("temp dir");
        let path = directory.path().join("project.json");
        let document = ProjectDocument::from_json(&minimal().to_string(), "test").expect("valid");
        document.save(&path).expect("save");
        assert!(path.is_file());
        assert!(!directory.path().join("project.json.tmp").exists());
        let reloaded = ProjectDocument::load(&path).expect("load");
        assert_eq!(document, reloaded);
    }

    #[test]
    fn a_missing_file_names_the_path() {
        let error = ProjectDocument::load(Path::new("/definitely/not/a/project.json"))
            .expect_err("missing");
        assert!(error.to_string().contains("/definitely/not/a/project.json"));
    }

    #[test]
    fn the_name_and_file_id_limits_match_the_oracle() {
        assert!(valid_name("UNTITLED"));
        assert!(valid_name("My Song_2"));
        assert!(!valid_name(""));
        assert!(!valid_name(&"x".repeat(33)));
        assert!(!valid_name("slash/name"));
        assert!(valid_file_id("PROJECT-0001"));
        assert!(!valid_file_id("PROJECT-1"));
        assert!(!valid_file_id("project-0001"));
    }
}
