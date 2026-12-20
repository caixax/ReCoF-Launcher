//! One error type for the whole launcher.
//!
//! Every variant carries a stable Fluent message id so the UI can show a
//! translated, understandable sentence, plus a `Display` form with the
//! technical detail that goes to the log. The two are never the same text:
//! the user gets the message id, the log gets `Display`.

use std::path::PathBuf;

pub type Result<T> = std::result::Result<T, Error>;

/// A name and value pair handed to Fluent when formatting a message.
pub type MessageArgs = Vec<(&'static str, String)>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("io error: {0}")]
    PlainIo(#[from] std::io::Error),

    #[error("this operation is not available on this platform: {0}")]
    NotSupported(&'static str),

    #[error("{0}")]
    Platform(#[from] recof_platform::PlatformError),

    #[error("{0} holds no cof.exe")]
    NoGameExe(PathBuf),

    #[error("{0} holds no cryoffear directory")]
    NoGameDir(PathBuf),

    #[error("no Proton build is installed in Steam")]
    NoProton,

    #[error("the Proton build needs the Steam tool {0}, which is not installed")]
    NoProtonRuntime(u32),

    #[error("the install journal is unusable: {detail}")]
    Journal { detail: String },

    #[error("stopped on purpose at {point}")]
    Interrupted { point: String },

    #[error("{0}")]
    Verify(#[from] crate::manifest::VerifyError),

    #[error("{0}")]
    Net(#[from] crate::net::NetError),

    #[error("the release does not include {0}")]
    MissingAsset(String),

    #[error("the command line would be {length} bytes, more than the engine takes")]
    CommandLineTooLong { length: usize },

    #[error("campaign {name}: {detail}")]
    Campaign {
        message_id: &'static str,
        name: String,
        detail: String,
    },
}

impl Error {
    /// Wraps an io error with the path that caused it.
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Error::Io {
            path: path.into(),
            source,
        }
    }

    /// The Fluent message id the UI shows for this error.
    pub fn message_id(&self) -> &'static str {
        match self {
            Error::Io { .. } | Error::PlainIo(_) => "err-io",
            Error::NotSupported(_) => "err-not-supported",
            Error::Platform(inner) => inner.message_id(),
            Error::NoGameExe(_) => "err-no-game-exe",
            Error::NoGameDir(_) => "err-no-game-dir",
            Error::NoProton => "launch-no-proton",
            Error::NoProtonRuntime(_) => "launch-no-runtime",
            Error::Journal { .. } => "err-journal",
            Error::Interrupted { .. } => "err-interrupted",
            Error::Verify(inner) => inner.message_id(),
            Error::Net(inner) => inner.message_id(),
            Error::MissingAsset(_) => "err-bad-manifest",
            Error::CommandLineTooLong { .. } => "err-command-line-too-long",
            Error::Campaign { message_id, .. } => message_id,
        }
    }

    /// Values the translated message may interpolate.
    pub fn message_args(&self) -> MessageArgs {
        match self {
            Error::Io { path, .. } => vec![("path", path.display().to_string())],
            Error::PlainIo(_) => Vec::new(),
            Error::NotSupported(_) => Vec::new(),
            Error::Platform(inner) => inner.message_args(),
            Error::NoGameExe(path) | Error::NoGameDir(path) => {
                vec![("path", path.display().to_string())]
            }
            Error::NoProton => Vec::new(),
            Error::NoProtonRuntime(app_id) => vec![("app", app_id.to_string())],
            Error::Net(inner) => inner.message_args(),
            Error::CommandLineTooLong { length } => vec![
                ("length", length.to_string()),
                ("limit", crate::launch::MAX_COMMAND_LINE.to_string()),
            ],
            Error::Campaign { name, .. } => vec![("name", name.clone())],
            Error::Journal { .. }
            | Error::Interrupted { .. }
            | Error::Verify(_)
            | Error::MissingAsset(_) => Vec::new(),
        }
    }
}

/// Adds the path to an io error without a closure at every call site.
pub trait IoResultExt<T> {
    fn at(self, path: impl Into<PathBuf>) -> Result<T>;
}

impl<T> IoResultExt<T> for std::io::Result<T> {
    fn at(self, path: impl Into<PathBuf>) -> Result<T> {
        self.map_err(|source| Error::io(path, source))
    }
}
