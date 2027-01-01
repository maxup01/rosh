use std::path::{Path, PathBuf};

#[cfg(windows)]
use std::sync::OnceLock;

use error::RomashError;
#[cfg(windows)]
use regex::Regex;

use util::change_process_directory;

pub struct DirectoryManager {
    absolute_path: PathBuf,
}

impl DirectoryManager {
    pub fn new(absolute_path: PathBuf) -> Self {
        Self { absolute_path }
    }

    /// Changes shell working directory if input is valid
    pub fn change_directory(&mut self, input: &str) -> Result<(), RomashError> {
        let path_after_change: PathBuf = if Self::is_absolute(input) {
            PathBuf::from(&input)
        } else {
            let mut path = self.absolute_path.clone();

            for arg in input.split('/') {
                match arg {
                    "" | "." => {}
                    ".." => {
                        if !path.pop() {
                            return Err(RomashError::PathAboveRoot);
                        }
                    }
                    _ => path.push(arg),
                }
            }

            path
        };

        change_process_directory(&path_after_change)?;

        self.absolute_path = path_after_change;

        Ok(())
    }

    #[cfg(unix)]
    fn is_absolute(input: &str) -> bool {
        input.starts_with("/")
    }

    #[cfg(windows)]
    fn is_absolute(input: &str) -> bool {
        static RE_ABSOLUTE_CHECK: OnceLock<Regex> = OnceLock::new();
        let re = RE_ABSOLUTE_CHECK.get_or_init(|| {
            Regex::new(r"[a-zA-Z]:/$").expect("Invalid regex for checking if path is absolute")
        });

        re.is_match(input)
    }

    /// Returns path of current directory where shell process is working
    pub fn path(&self) -> &Path {
        self.absolute_path.as_path()
    }
}

#[cfg(test)]
#[path = "manager_tests.rs"]
mod tests;
