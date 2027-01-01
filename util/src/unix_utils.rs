use error::RomashError;
use nix::unistd::dup2;
use std::{fs::OpenOptions, os::unix::io::OwnedFd, path::Path};

/// Creates or truncates file with given path depending oon if file exists and point file descriptor
pub fn attach_file_to_fd<P: AsRef<Path>>(path: P, fd: &mut OwnedFd) -> Result<(), RomashError> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&path)?;

    let file_fd: OwnedFd = file.into();

    dup2(&file_fd, fd)?;

    Ok(())
}

#[cfg(test)]
#[path = "unix_utils_tests.rs"]
mod tests;
