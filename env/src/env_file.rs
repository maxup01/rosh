use error::RomashError;
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Seek, Write},
    path::{Path, PathBuf},
};

pub const ENV_FILE_NAME: &str = ".rmshsrc";

pub struct EnvFileManager {
    file_path: PathBuf,
    file: File,
}

impl EnvFileManager {
    pub fn new(file_path: &Path) -> Result<Self, RomashError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .truncate(false)
            .create(true)
            .open(file_path)?;

        Ok(Self {
            file_path: file_path.to_path_buf(),
            file,
        })
    }

    /// Returns all environment variables included in desired file, if reading line fails returns error
    pub fn get_all_env_variables(&self) -> Result<HashMap<String, String>, RomashError> {
        let mut file_ref = &self.file;
        file_ref.rewind()?;

        let mut env_variables = HashMap::new();
        let mut reader = BufReader::new(file_ref);
        let mut line = String::new();

        loop {
            let len = reader.read_line(&mut line)?;

            if len == 0 {
                break; // Stop looping when EOF is hit
            }

            if !line.starts_with("#") {
                let elements = line.split('=').collect::<Vec<_>>();

                if elements.len() > 1 {
                    let key = elements[0].trim().to_string();
                    let value = elements[1].trim().to_string();

                    let _ = env_variables.insert(key, value);
                }
            }

            line.clear();
        }

        Ok(env_variables)
    }

    /// Updates value when variable exists, but if not it creates new one with given data
    pub fn update(&mut self, key: &str, value: &str) -> Result<(), RomashError> {
        const ENV_TEMPORARY_FILE_NAME: &str = ".temp-rmshsrc";

        let mut existing_variables = self.get_all_env_variables()?;
        existing_variables.insert(key.to_string(), value.to_string());

        let temp_file_path = match self.file_path.parent() {
            Some(path) => path.join(ENV_TEMPORARY_FILE_NAME),
            None => PathBuf::new().join(ENV_TEMPORARY_FILE_NAME),
        };

        {
            let mut writer = File::create(&temp_file_path)?;

            for (key, value) in existing_variables {
                writeln!(writer, "{}={}", key, value)?;
            }

            writer.flush()?;
        }

        fs::rename(&temp_file_path, &self.file_path)?;

        self.file = File::open(&self.file_path)?;

        Ok(())
    }
}

#[cfg(test)]
#[path = "env_file_tests.rs"]
mod tests;
