//! XDG roots. No fixed user, no `/home/machinista` (plan 0121, decision 7).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use thiserror::Error;

const APP: &str = "machinista";

/// Why the XDG roots could not be resolved.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PathError {
    /// `HOME` and at least one XDG variable are both unset.
    #[error(
        "cannot determine HOME or the XDG directories; set HOME, or XDG_CONFIG_HOME, XDG_STATE_HOME and XDG_CACHE_HOME"
    )]
    MissingHome,
}

/// The three roots the product writes under, already suffixed with the application name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Xdg {
    config_home: PathBuf,
    state_home: PathBuf,
    cache_home: PathBuf,
    data_home: PathBuf,
}

impl Xdg {
    /// Resolve the roots from explicit values; `None` or an empty value falls back to `HOME`.
    ///
    /// Tests call this with throwaway directories. The binary calls [`Xdg::from_env`].
    pub fn resolve(
        config_home: Option<PathBuf>,
        state_home: Option<PathBuf>,
        cache_home: Option<PathBuf>,
        home: Option<PathBuf>,
    ) -> Result<Xdg, PathError> {
        Xdg::resolve_with_data(config_home, state_home, cache_home, None, home)
    }

    /// Resolve all four roots, including `$XDG_DATA_HOME`.
    pub fn resolve_with_data(
        config_home: Option<PathBuf>,
        state_home: Option<PathBuf>,
        cache_home: Option<PathBuf>,
        data_home: Option<PathBuf>,
        home: Option<PathBuf>,
    ) -> Result<Xdg, PathError> {
        let home = home.filter(|path| !path.as_os_str().is_empty());
        let fallback = |xdg: Option<PathBuf>, suffix: &str| -> Result<PathBuf, PathError> {
            let value = xdg.filter(|path| !path.as_os_str().is_empty());
            match (value, home.as_ref()) {
                (Some(path), _) => Ok(path),
                (None, Some(home)) => Ok(home.join(suffix)),
                (None, None) => Err(PathError::MissingHome),
            }
        };
        Ok(Xdg {
            config_home: fallback(config_home, ".config")?,
            state_home: fallback(state_home, ".local/state")?,
            cache_home: fallback(cache_home, ".cache")?,
            data_home: fallback(data_home, ".local/share")?,
        })
    }

    /// Resolve the roots from the process environment.
    pub fn from_env() -> Result<Xdg, PathError> {
        Xdg::resolve_with_data(
            env_path("XDG_CONFIG_HOME"),
            env_path("XDG_STATE_HOME"),
            env_path("XDG_CACHE_HOME"),
            env_path("XDG_DATA_HOME"),
            env_path("HOME"),
        )
    }

    /// `$XDG_CONFIG_HOME/machinista/config.toml`.
    pub fn config_file(&self) -> PathBuf {
        self.config_home.join(APP).join("config.toml")
    }

    /// `$XDG_CONFIG_HOME/machinista`.
    pub fn config_dir(&self) -> PathBuf {
        self.config_home.join(APP)
    }

    /// `$XDG_STATE_HOME/machinista`.
    pub fn state_dir(&self) -> PathBuf {
        self.state_home.join(APP)
    }

    /// `$XDG_STATE_HOME/machinista/logs`.
    pub fn log_dir(&self) -> PathBuf {
        self.state_dir().join("logs")
    }

    /// `$XDG_STATE_HOME/machinista/logs/machinista.log`.
    pub fn log_file(&self) -> PathBuf {
        self.log_dir().join("machinista.log")
    }

    /// `$XDG_CACHE_HOME/machinista`.
    pub fn cache_dir(&self) -> PathBuf {
        self.cache_home.join(APP)
    }

    /// `$XDG_CACHE_HOME/machinista`.
    pub fn cache_home(&self) -> &Path {
        &self.cache_home
    }

    /// `$XDG_DATA_HOME/machinista`.
    pub fn data_dir(&self) -> PathBuf {
        self.data_home.join(APP)
    }
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty() && value != OsStr::new(""))
        .map(PathBuf::from)
}
