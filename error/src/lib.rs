use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RomashError {
    #[cfg(unix)]
    #[error("unix error: {0}")]
    Unix(#[from] nix::Error),

    #[cfg(windows)]
    #[error("windows error: {0}")]
    Windows(#[from] windows::core::Error),

    #[cfg(unix)]
    #[error("no user entry found for uid {0}")]
    UserNotFound(libc::uid_t),

    #[cfg(windows)]
    #[error("no user entry found with name {0}")]
    UserNotFound(String),

    #[cfg(windows)]
    #[error("invalid UTF-16: {0}")]
    FromUtf16(#[from] std::string::FromUtf16Error),

    #[error("io error: {0}")]
    IO(#[from] io::Error),

    #[error("path escapes root: cannot go above '/' with '..'")]
    PathAboveRoot,
}

#[cfg(test)]
mod tests;
