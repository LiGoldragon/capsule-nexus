//! The configuration file: one archive of the Matrix's `Configuration`, kept
//! in the place's state directory under [`crate::CONFIGURATION_FILE_NAME`].
//! The translator's tool writes it whole and the Nexus reads it once, when
//! it starts; the Nexus rewrites it whole at each Configure.

use capsule::matrix::Configuration;
use capsule::signal::Model;
use capsule::CompleteConfiguration;
use signal::{ByteViewable, Restorable, Signal, Signalizable};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Why a configuration file could not be read or written.
#[derive(Debug)]
pub enum ConfigurationFileError {
    /// The file could not be read or written.
    Unreachable {
        path: PathBuf,
        error: std::io::Error,
    },
    /// The file is not an archive of a `Configuration`.
    Unarchived { path: PathBuf, error: String },
    /// The configuration names no id for these Models.
    Incomplete { path: PathBuf, missing: Vec<Model> },
}

impl std::fmt::Display for ConfigurationFileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreachable { path, error } => {
                write!(formatter, "{}: {error}", path.display())
            }
            Self::Unarchived { path, error } => {
                write!(
                    formatter,
                    "{}: not a configuration: {error}",
                    path.display()
                )
            }
            Self::Incomplete { path, missing } => {
                write!(formatter, "{}: no Latest for {missing:?}", path.display())
            }
        }
    }
}

impl std::error::Error for ConfigurationFileError {}

/// The configuration file at one path.
pub struct ConfigurationFile {
    path: PathBuf,
}

impl ConfigurationFile {
    /// The file at `path`, whatever it is called.
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// The file of a place, in its state directory.
    pub fn in_state(state: &Path) -> Self {
        Self::at(state.join(crate::CONFIGURATION_FILE_NAME))
    }

    /// The archive at the path, restored, with an id for every Model.
    pub fn read(&self) -> Result<CompleteConfiguration, ConfigurationFileError> {
        let bytes = std::fs::read(&self.path).map_err(|error| self.unreachable(error))?;
        let configuration = Signal::<Configuration>::from(bytes)
            .restore()
            .map_err(|error| ConfigurationFileError::Unarchived {
                path: self.path.clone(),
                error: error.to_string(),
            })?;
        self.complete(&configuration)
    }

    /// The configuration, when it names an id for every Model.
    pub fn complete(
        &self,
        configuration: &Configuration,
    ) -> Result<CompleteConfiguration, ConfigurationFileError> {
        CompleteConfiguration::of(configuration).map_err(|missing| {
            ConfigurationFileError::Incomplete {
                path: self.path.clone(),
                missing,
            }
        })
    }

    /// The configuration archived whole beside the path, then renamed over
    /// it, so a reader sees the old file or the new and never half of one.
    pub fn write(
        &self,
        configuration: &CompleteConfiguration,
    ) -> Result<(), ConfigurationFileError> {
        let archive = configuration.configuration().signalize().map_err(|error| {
            ConfigurationFileError::Unarchived {
                path: self.path.clone(),
                error: error.to_string(),
            }
        })?;
        let mut next = self.path.clone().into_os_string();
        next.push(".next");
        let next = PathBuf::from(next);
        let mut file = std::fs::File::create(&next).map_err(|error| self.unreachable(error))?;
        file.write_all(archive.bytes())
            .and_then(|()| file.sync_all())
            .map_err(|error| self.unreachable(error))?;
        std::fs::rename(&next, &self.path).map_err(|error| self.unreachable(error))
    }

    fn unreachable(&self, error: std::io::Error) -> ConfigurationFileError {
        ConfigurationFileError::Unreachable {
            path: self.path.clone(),
            error,
        }
    }
}
