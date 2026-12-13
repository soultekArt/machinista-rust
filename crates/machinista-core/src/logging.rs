//! The console and file log. One file per run under the state root, rotated on startup.

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use thiserror::Error;
use tracing_subscriber::Layer;
use tracing_subscriber::fmt::writer::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::LogLevel;

/// Rotate the log once it reaches this size; one previous file is kept.
pub const MAX_LOG_BYTES: u64 = 1_048_576;

/// Why logging could not be started.
#[derive(Debug, Error)]
pub enum LogError {
    /// The log directory or file could not be created or opened.
    #[error("cannot write the log in {path}: {source}")]
    Io {
        /// The directory or file that failed.
        path: PathBuf,
        /// The OS error.
        #[source]
        source: io::Error,
    },
    /// A global subscriber is already installed.
    #[error("logging is already installed: {0}")]
    Installed(String),
}

/// Keeps the file writer alive for the life of the process.
#[derive(Debug, Clone)]
pub struct LogHandle {
    path: PathBuf,
}

impl LogHandle {
    /// The file this run writes to.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Install the console (stderr) and file subscribers.
pub fn init(level: LogLevel, log_dir: &Path) -> Result<LogHandle, LogError> {
    std::fs::create_dir_all(log_dir).map_err(|source| LogError::Io {
        path: log_dir.to_path_buf(),
        source,
    })?;
    let path = log_dir.join("machinista.log");
    rotate(&path, MAX_LOG_BYTES).map_err(|source| LogError::Io {
        path: path.clone(),
        source,
    })?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|source| LogError::Io {
            path: path.clone(),
            source,
        })?;
    let writer = FileWriter(Arc::new(Mutex::new(file)));
    let filter = level.filter();
    let console = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_writer(io::stderr)
        .with_filter(filter);
    let file_layer = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_writer(writer)
        .with_filter(filter);
    tracing_subscriber::registry()
        .with(console)
        .with(file_layer)
        .try_init()
        .map_err(|error| LogError::Installed(error.to_string()))?;
    tracing::debug!(log = %path.display(), level = %level, "logging started");
    Ok(LogHandle { path })
}

/// Move `path` to `path.1` when it has grown past `max_bytes`, keeping one previous file.
pub fn rotate(path: &Path, max_bytes: u64) -> io::Result<()> {
    let size = match std::fs::metadata(path) {
        Ok(metadata) => metadata.len(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if size < max_bytes {
        return Ok(());
    }
    let previous = path.with_extension("log.1");
    match std::fs::rename(path, &previous) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[derive(Clone)]
struct FileWriter(Arc<Mutex<File>>);

impl<'a> MakeWriter<'a> for FileWriter {
    type Writer = FileGuard;

    fn make_writer(&'a self) -> FileGuard {
        FileGuard(Arc::clone(&self.0))
    }
}

struct FileGuard(Arc<Mutex<File>>);

impl Write for FileGuard {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let mut file = self
            .0
            .lock()
            .map_err(|_| io::Error::other("log file lock poisoned"))?;
        file.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        let mut file = self
            .0
            .lock()
            .map_err(|_| io::Error::other("log file lock poisoned"))?;
        file.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_log_is_not_rotated() {
        let directory = tempfile::tempdir().expect("temp dir");
        let path = directory.path().join("machinista.log");
        std::fs::write(&path, "short").expect("write");
        rotate(&path, 1024).expect("rotate");
        assert!(path.is_file());
        assert!(!path.with_extension("log.1").exists());
    }

    #[test]
    fn a_large_log_moves_to_one_previous_file() {
        let directory = tempfile::tempdir().expect("temp dir");
        let path = directory.path().join("machinista.log");
        std::fs::write(&path, vec![b'x'; 2048]).expect("write");
        rotate(&path, 1024).expect("rotate");
        assert!(!path.exists());
        assert!(path.with_extension("log.1").is_file());
        std::fs::write(&path, "fresh").expect("write");
        rotate(&path, 1024).expect("rotate");
        assert!(path.is_file(), "a fresh small log stays");
    }

    #[test]
    fn a_missing_log_is_not_an_error() {
        let directory = tempfile::tempdir().expect("temp dir");
        rotate(&directory.path().join("missing.log"), 1).expect("missing is fine");
    }
}
