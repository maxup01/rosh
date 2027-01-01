use error::RomashError;
use regex::Regex;
use std::{
    borrow::Cow,
    ffi::CString,
    path::{Path, PathBuf},
    sync::OnceLock,
    vec::Vec,
};

#[cfg(unix)]
use nix::unistd::{chdir, getcwd};

#[cfg(windows)]
use std::{ffi::OsString, os::windows::ffi::OsStringExt};

#[cfg(windows)]
use windows::{
    core::{self, HSTRING},
    Win32::{
        Foundation::MAX_PATH,
        Storage::FileSystem::{
            GetFileAttributesW, FILE_ATTRIBUTE_DIRECTORY, INVALID_FILE_ATTRIBUTES,
        },
        System::Environment::{GetCurrentDirectoryW, SetCurrentDirectoryW},
    },
};

/// Returns CString and panics if sequence contains null terminator inside
pub fn character_sequence_to_cstring(sequence: Cow<'_, str>) -> CString {
    CString::new(sequence.as_ref()).expect("Character sequence contains null terminator")
}

static RE_VAR_EXTRACTION: OnceLock<Regex> = OnceLock::new();

/// Returns names of variables contained in given input
pub fn extract_variable_names(input: &str) -> Vec<(&str, &str)> {
    let re = RE_VAR_EXTRACTION.get_or_init(|| {
        Regex::new(r"\$\{([^}]+)\}").expect("Wrong pattern for matching variable names")
    });

    re.captures_iter(input)
        .map(|cap| (cap.get(1).unwrap().as_str(), cap.get(0).unwrap().as_str()))
        .collect()
}

static RE_VAR_DECLARATION: OnceLock<Regex> = OnceLock::new();

/// Returns variable keys and values
pub fn parse_declarated_variable(input: &str) -> Option<(String, String)> {
    let re = RE_VAR_DECLARATION.get_or_init(|| {
        Regex::new(r#"^\s*persist\s+(?P<key>[A-Z_][A-Z0-9_]*)\s*=\s*"(?P<value>[^"]*)"\s*$"#)
            .expect("Wrong pattern for matching declarated variable")
    });

    re.captures(input)
        .map(|captures| (captures["key"].to_string(), captures["value"].to_string()))
}

#[cfg(unix)]
pub fn get_process_current_directory() -> Result<PathBuf, RomashError> {
    let path = getcwd()?;

    Ok(path)
}

#[cfg(windows)]
pub fn get_process_current_directory() -> Result<PathBuf, RomashError> {
    unsafe {
        // 1. Create a buffer to hold the path.
        // MAX_PATH (260) is standard, but paths can be longer
        let mut buffer = [0u16; MAX_PATH as usize];

        // 2. Call the API. Pass None for the current process
        let size = GetCurrentDirectoryW(Some(&mut buffer));

        if size == 0 {
            return Err(RomashError::Windows(core::Error::from_thread()));
        }

        // 3. Convert the UTF-16 buffer to a OsString
        let os_str = OsString::from_wide(&buffer[0..(size as usize)]);

        Ok(PathBuf::from(os_str))
    }
}

/// Checks if stat mode flag indicates that path checked is directory
#[cfg(unix)]
pub fn is_directory(st_mode: u32) -> bool {
    const S_IFMT: u32 = 0o170000; // Bitmask for file type
    const S_IFDIR: u32 = 0o040000; // Bit pattern for directory

    (st_mode & S_IFMT) == S_IFDIR
}

#[cfg(unix)]
pub fn change_process_directory<P: AsRef<Path>>(path: P) -> Result<(), RomashError> {
    chdir(path.as_ref())?;

    Ok(())
}

#[cfg(windows)]
pub fn change_process_directory<P: AsRef<Path>>(path: P) -> Result<(), RomashError> {
    let path_str = path.as_ref().to_str().expect("Invalid characters");
    let path_h = HSTRING::from(path_str);

    unsafe {
        let file_attr = GetFileAttributesW(&path_h);

        if file_attr == INVALID_FILE_ATTRIBUTES {
            return Err(RomashError::Windows(core::Error::from_thread()));
        }

        if (file_attr & FILE_ATTRIBUTE_DIRECTORY.0) != 0 {
            if SetCurrentDirectoryW(&path_h).into() {
                Ok(())
            } else {
                Err(RomashError::Windows(core::Error::from_thread()))
            }
        } else {
            Err(RomashError::Windows(core::Error::from_thread()))
        }
    }
}

#[cfg(test)]
#[path = "util_tests.rs"]
mod tests;
