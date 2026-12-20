//! The XDG library root, relative asset resolution and preset documents (ticket 0151).

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use thiserror::Error;

use crate::config::Config;
use crate::paths::Xdg;
use crate::project::{ProjectDocument, ProjectError, save_atomic};

/// Resolve the library root: `--root` override, then `[library] root`, then XDG data home.
pub fn resolve_library_root(xdg: &Xdg, configured: &str, override_path: Option<&Path>) -> PathBuf {
    if let Some(path) = override_path {
        return path.to_path_buf();
    }
    if !configured.is_empty() {
        return PathBuf::from(configured);
    }
    xdg.data_dir()
}

/// Why an asset path could not be used.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum AssetError {
    /// The path was empty, absolute where a relative one is required, or used `..`/a hidden name.
    #[error("invalid library path `{0}`")]
    InvalidPath(String),
    /// The file is missing.
    #[error("missing asset {path}")]
    Missing {
        /// The resolved path that does not exist.
        path: PathBuf,
    },
    /// The path is not a regular file.
    #[error("asset {path} is not a readable regular file")]
    NotFile {
        /// The resolved path.
        path: PathBuf,
    },
}

/// Resolve a project/preset relative sample or state path against its containing folder.
///
/// Absolute paths stay absolute. Relative paths are joined to `base` and normalized lexically
/// without touching the filesystem, so saving the project never rewrites the stored string.
pub fn resolve_project_asset(base: &Path, stored: &str) -> PathBuf {
    let path = Path::new(stored);
    if path.is_absolute() {
        normalize(path)
    } else {
        normalize(&base.join(path))
    }
}

fn normalize(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                result.pop();
            }
            other => result.push(other.as_os_str()),
        }
    }
    if result.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        result
    }
}

/// Validate a relative library path (`""` is the root). No absolute paths, backslashes, NULs,
/// control characters, hidden components, `.` or `..`.
pub fn safe_relative(value: &str) -> Result<Vec<String>, AssetError> {
    let invalid = || AssetError::InvalidPath(value.to_owned());
    if value.is_empty() {
        return Ok(Vec::new());
    }
    if value.starts_with('/') || value.contains('\\') || value.chars().any(|c| c.is_control()) {
        return Err(invalid());
    }
    let mut parts = Vec::new();
    for component in value.split('/') {
        if component.is_empty()
            || component == "."
            || component == ".."
            || component.starts_with('.')
            || component.len() > 240
        {
            return Err(invalid());
        }
        parts.push(component.to_owned());
    }
    Ok(parts)
}

/// One library folder entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryEntry {
    /// File or folder name.
    pub name: String,
    /// True for a folder.
    pub folder: bool,
    /// Size in bytes (0 for folders).
    pub size: u64,
    /// Modification time in seconds since the epoch.
    pub modified: i64,
}

/// One source in the read-only library view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibrarySource {
    /// Stable source id (`sd`).
    pub id: String,
    /// Human label.
    pub name: String,
    /// Read-only in Milestone 2.
    pub read_only: bool,
}

/// Why the library could not be read.
#[derive(Debug, Error)]
pub enum LibraryError {
    /// An unsafe path.
    #[error("{0}")]
    Path(#[from] AssetError),
    /// The filesystem operation failed.
    #[error("cannot read {path}: {source}")]
    Io {
        /// Path involved.
        path: PathBuf,
        /// OS error.
        #[source]
        source: std::io::Error,
    },
}

/// The XDG library root (`projects/`, `samples/`, `presets/`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    root: PathBuf,
}

impl Library {
    /// Wrap a library root; directories are created lazily when writing.
    pub fn new(root: impl Into<PathBuf>) -> Library {
        Library { root: root.into() }
    }

    /// Resolve from the XDG roots, config value and CLI override.
    pub fn resolve(xdg: &Xdg, config: &Config, override_path: Option<&Path>) -> Library {
        Library::new(resolve_library_root(
            xdg,
            &config.library.root,
            override_path,
        ))
    }

    /// The root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `projects/`.
    pub fn projects_dir(&self) -> PathBuf {
        self.root.join("projects")
    }

    /// `samples/`.
    pub fn samples_dir(&self) -> PathBuf {
        self.root.join("samples")
    }

    /// `presets/`.
    pub fn presets_dir(&self) -> PathBuf {
        self.root.join("presets")
    }

    /// `presets/Sounds`.
    pub fn sounds_dir(&self) -> PathBuf {
        self.presets_dir().join("Sounds")
    }

    /// `presets/Groups`.
    pub fn groups_dir(&self) -> PathBuf {
        self.presets_dir().join("Groups")
    }

    /// The original app's current project path.
    pub fn current_project(&self) -> PathBuf {
        self.projects_dir().join("current.json")
    }

    /// The sources exposed by the read-only library view.
    pub fn sources(&self) -> Vec<LibrarySource> {
        vec![LibrarySource {
            id: "sd".to_owned(),
            name: "SD CARD".to_owned(),
            read_only: true,
        }]
    }

    /// List one folder under `samples/`, sorted folders first then case-folded name.
    pub fn list_samples(&self, relative: &str) -> Result<Vec<LibraryEntry>, LibraryError> {
        let parts = safe_relative(relative)?;
        let directory = self.samples_dir().join(parts.join("/"));
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Vec::new());
            }
            Err(source) => {
                return Err(LibraryError::Io {
                    path: directory,
                    source,
                });
            }
        };
        let mut rows = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if metadata.file_type().is_symlink() {
                continue;
            }
            let folder = metadata.is_dir();
            if !folder {
                let lower = name.to_ascii_lowercase();
                if !(lower.ends_with(".wav") || lower.ends_with(".mp3")) {
                    continue;
                }
                if !metadata.is_file() {
                    continue;
                }
            }
            let modified = metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|duration| duration.as_secs() as i64)
                .unwrap_or(0);
            rows.push(LibraryEntry {
                name,
                folder,
                size: if folder { 0 } else { metadata.len() },
                modified,
            });
            if rows.len() > 10_000 {
                return Err(LibraryError::Io {
                    path: directory,
                    source: std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "more than 10,000 entries in one folder",
                    ),
                });
            }
        }
        rows.sort_by(|a, b| {
            (!a.folder, a.name.to_lowercase()).cmp(&(!b.folder, b.name.to_lowercase()))
        });
        Ok(rows)
    }

    /// Resolve an existing regular sample file inside `samples/`, refusing symlinks and escapes.
    pub fn sample_file(&self, relative: &str) -> Result<PathBuf, AssetError> {
        let parts = safe_relative(relative)?;
        let mut current = self.samples_dir();
        for (index, part) in parts.iter().enumerate() {
            current.push(part);
            let metadata = fs::symlink_metadata(&current).map_err(|_| AssetError::Missing {
                path: current.clone(),
            })?;
            if metadata.file_type().is_symlink() {
                return Err(AssetError::InvalidPath(relative.to_owned()));
            }
            if index + 1 == parts.len() && !metadata.is_file() {
                return Err(AssetError::NotFile {
                    path: current.clone(),
                });
            }
        }
        if parts.is_empty() {
            return Err(AssetError::NotFile { path: current });
        }
        Ok(current)
    }

    /// Resolve a project's sample/zone path relative to the project file's folder; ensures the
    /// file exists.
    pub fn resolve_project_sample(
        &self,
        project_path: &Path,
        stored: &str,
    ) -> Result<PathBuf, AssetError> {
        let base = project_path.parent().unwrap_or_else(|| Path::new("."));
        let resolved = resolve_project_asset(base, stored);
        match fs::metadata(&resolved) {
            Ok(metadata) if metadata.is_file() => Ok(resolved),
            Ok(_) => Err(AssetError::NotFile { path: resolved }),
            Err(_) => Err(AssetError::Missing { path: resolved }),
        }
    }

    /// List preset entries under `presets/Sounds` and `presets/Groups`.
    pub fn list_presets(&self) -> Vec<PresetEntry> {
        let mut entries = Vec::new();
        for (kind, dir) in [
            (PresetKind::Sound, self.sounds_dir()),
            (PresetKind::Group, self.groups_dir()),
        ] {
            let Ok(items) = fs::read_dir(&dir) else {
                continue;
            };
            for item in items.flatten() {
                let path = item.path();
                let Ok(metadata) = fs::symlink_metadata(&path) else {
                    continue;
                };
                if metadata.file_type().is_symlink() {
                    continue;
                }
                let name = item.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') {
                    continue;
                }
                if metadata.is_dir() {
                    let preset_path = path.join("Preset.json");
                    if let Ok(meta) = fs::symlink_metadata(&preset_path)
                        && meta.is_file()
                    {
                        let (valid, detail) = match PresetDocument::load(&preset_path) {
                            Ok(preset) => (true, preset.name),
                            Err(error) => (false, error.to_string()),
                        };
                        entries.push(PresetEntry {
                            kind,
                            name,
                            path: preset_path,
                            valid,
                            detail,
                            size: meta.len(),
                        });
                    }
                } else if metadata.is_file() && name.to_lowercase().ends_with(".sound") {
                    let (valid, detail) = match SoundLink::load(&path) {
                        Ok(link) => (true, link.format),
                        Err(error) => (false, error.to_string()),
                    };
                    entries.push(PresetEntry {
                        kind,
                        name,
                        path,
                        valid,
                        detail,
                        size: metadata.len(),
                    });
                }
            }
        }
        entries.sort_by(|a, b| {
            (a.kind.as_str(), a.name.to_lowercase()).cmp(&(b.kind.as_str(), b.name.to_lowercase()))
        });
        entries
    }

    /// Save a preset under `presets/Sounds/<name>/Preset.json` or `presets/Groups/<name>/...`.
    pub fn save_preset(&self, preset: &PresetDocument) -> Result<PathBuf, PresetError> {
        preset.validate()?;
        let dir = match preset.kind {
            PresetKind::Sound => self.sounds_dir(),
            PresetKind::Group => self.groups_dir(),
        };
        let folder = dir.join(&preset.name);
        if folder.exists() {
            return Err(PresetError::Exists(folder));
        }
        fs::create_dir_all(&folder).map_err(|source| PresetError::Io {
            path: folder.clone(),
            source,
        })?;
        let path = folder.join("Preset.json");
        let mut text = serde_json::to_string_pretty(preset).map_err(|error| PresetError::Json {
            message: error.to_string(),
        })?;
        text.push('\n');
        save_atomic(&path, &text).map_err(PresetError::Project)?;
        Ok(path)
    }
}

/// Preset kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum PresetKind {
    /// A single Sound/pad preset.
    Sound,
    /// A Group preset.
    Group,
}

impl PresetKind {
    /// Uppercase string used in `Preset.json`.
    pub fn as_str(self) -> &'static str {
        match self {
            PresetKind::Sound => "SOUND",
            PresetKind::Group => "GROUP",
        }
    }
}

/// A listing row for a preset or `.sound` link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetEntry {
    /// SOUND or GROUP.
    pub kind: PresetKind,
    /// File or directory name.
    pub name: String,
    /// Full path to the JSON document.
    pub path: PathBuf,
    /// Whether it parsed and validated.
    pub valid: bool,
    /// Preset name or error/format detail.
    pub detail: String,
    /// File size in bytes.
    pub size: u64,
}

/// Why a preset could not be loaded, validated or saved.
#[derive(Debug, Error)]
pub enum PresetError {
    /// File read failure.
    #[error("cannot read {path}: {source}")]
    Read {
        /// Path.
        path: PathBuf,
        /// OS error.
        #[source]
        source: std::io::Error,
    },
    /// JSON parse/serialize failure.
    #[error("invalid preset JSON: {message}")]
    Json {
        /// Serde message.
        message: String,
    },
    /// Shape/validation failure.
    #[error("invalid preset: {0}")]
    Invalid(String),
    /// The destination already exists.
    #[error("preset already exists at {0}")]
    Exists(PathBuf),
    /// IO write failure.
    #[error("cannot write {path}: {source}")]
    Io {
        /// Path.
        path: PathBuf,
        /// OS error.
        #[source]
        source: std::io::Error,
    },
    /// Underlying project validation error.
    #[error("{0}")]
    Project(ProjectError),
}

impl From<ProjectError> for PresetError {
    fn from(error: ProjectError) -> Self {
        PresetError::Project(error)
    }
}

/// A `Preset.json` wrapper (`FEATURE.md` section 8).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresetDocument {
    /// `Machinista-preset` (older spellings accepted on load).
    pub format: String,
    /// Format version 1.
    pub version: u32,
    /// SOUND or GROUP.
    pub kind: PresetKind,
    /// Preset name, 1-32 safe characters.
    pub name: String,
    /// Embedded project snapshot.
    pub project: ProjectDocument,
    /// Unknown wrapper fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl PresetDocument {
    /// Parse and validate preset JSON.
    pub fn from_json(text: &str) -> Result<PresetDocument, PresetError> {
        let preset: PresetDocument =
            serde_json::from_str(text).map_err(|error| PresetError::Json {
                message: error.to_string(),
            })?;
        preset.validate()?;
        Ok(preset)
    }

    /// Load and validate a preset file.
    pub fn load(path: &Path) -> Result<PresetDocument, PresetError> {
        let text = fs::read_to_string(path).map_err(|source| PresetError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        let mut preset = PresetDocument::from_json(&text)?;
        // The file's parent folder is authoritative for its name only if the wrapper name matches
        // the on-disk folder is not required by the original format; keep the wrapper name.
        if preset.name.is_empty() {
            preset.name = path
                .parent()
                .and_then(Path::file_name)
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
        }
        preset.validate()?;
        Ok(preset)
    }

    /// Validate format, version, kind, name and embedded project.
    pub fn validate(&self) -> Result<(), PresetError> {
        if !matches!(
            self.format.as_str(),
            "Machinista-preset" | "Machinist-preset" | "maschineOS-preset"
        ) {
            return Err(PresetError::Invalid(format!(
                "unknown format `{}`",
                self.format
            )));
        }
        if self.version != 1 {
            return Err(PresetError::Invalid(format!(
                "unsupported version {}",
                self.version
            )));
        }
        if !valid_preset_name(&self.name) {
            return Err(PresetError::Invalid(
                "name must be 1-32 characters of A-Z, a-z, 0-9, space, underscore or dash"
                    .to_owned(),
            ));
        }
        self.project
            .validate("the preset")
            .map_err(PresetError::Project)?;
        Ok(())
    }

    /// Serialize pretty JSON with a trailing newline.
    pub fn to_json(&self) -> Result<String, PresetError> {
        self.validate()?;
        let mut text = serde_json::to_string_pretty(self).map_err(|error| PresetError::Json {
            message: error.to_string(),
        })?;
        text.push('\n');
        Ok(text)
    }

    /// Resolve this preset's bundled assets relative to the preset directory, in memory only.
    pub fn resolved_project(&self, preset_dir: &Path) -> Result<ProjectDocument, PresetError> {
        let mut project = self.project.clone();
        let mut missing = None;
        for group in &mut project.groups {
            for pad in &mut group.pads {
                if let Some(sample) = pad.sample_path().map(str::to_owned) {
                    let resolved = resolve_project_asset(preset_dir, &sample);
                    if !resolved.is_file() {
                        missing.get_or_insert(resolved.clone());
                    }
                    pad.sample = Some(Value::String(resolved.to_string_lossy().into_owned()));
                }
                if let Some(zones) = pad.zones.as_mut() {
                    for zone in zones {
                        let resolved = resolve_project_asset(preset_dir, &zone.sample);
                        if !resolved.is_file() {
                            missing.get_or_insert(resolved.clone());
                        }
                        zone.sample = resolved.to_string_lossy().into_owned();
                    }
                }
            }
        }
        if let Some(path) = missing {
            return Err(PresetError::Project(ProjectError::Read {
                path,
                source: std::io::Error::new(std::io::ErrorKind::NotFound, "missing preset sample"),
            }));
        }
        Ok(project)
    }
}

fn valid_preset_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, ' ' | '_' | '-')
        })
}

/// A `.sound` JSON link or bank-sound wrapper, preserved without interpreting all fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundLink {
    /// Format tag (`Machinista-sound-link`, `Machinista-bank-sound`, ...).
    pub format: String,
    /// Other fields preserved as-is.
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

impl SoundLink {
    /// Load and check that a `.sound` file is a JSON object with a format string.
    pub fn load(path: &Path) -> Result<SoundLink, PresetError> {
        let text = fs::read_to_string(path).map_err(|source| PresetError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        SoundLink::from_json(&text)
    }

    /// Parse and validate a `.sound` JSON document from text.
    pub fn from_json(text: &str) -> Result<SoundLink, PresetError> {
        let value: Value = serde_json::from_str(text).map_err(|error| PresetError::Json {
            message: error.to_string(),
        })?;
        let Some(object) = value.as_object() else {
            return Err(PresetError::Invalid(
                "a .sound file must be an object".to_owned(),
            ));
        };
        let Some(format) = object.get("format").and_then(Value::as_str) else {
            return Err(PresetError::Invalid(
                "a .sound file needs a format".to_owned(),
            ));
        };
        if !format.starts_with("Machinista-") {
            return Err(PresetError::Invalid(format!(
                "unknown sound format `{format}`"
            )));
        }
        Ok(SoundLink {
            format: format.to_owned(),
            rest: object
                .iter()
                .filter(|(key, _)| key.as_str() != "format")
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        })
    }
}
