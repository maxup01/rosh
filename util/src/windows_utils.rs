use error::RomashError;
use std::{fs::OpenOptions, path::Path, process::Stdio};

/// Creates file if not exists and truncates if it exists
pub fn get_file_handle<P: AsRef<Path>>(path: P) -> Result<Stdio, RomashError> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;

    Ok(Stdio::from(file))
}

#[cfg(test)]
#[path = "windows_utils_tests.rs"]
mod tests;
