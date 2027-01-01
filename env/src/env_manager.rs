use error::RomashError;
use std::collections::HashMap;

#[cfg(windows)]
use std::path::PathBuf;

#[cfg(unix)]
use nix::unistd::{geteuid, User};

#[cfg(windows)]
use windows::{
    core::{self, PCWSTR, PWSTR},
    Win32::{
        System::{Environment::ExpandEnvironmentStringsW, WindowsProgramming::GetUserNameW},
        UI::Shell::{FOLDERID_Profile, SHGetKnownFolderPath, KF_FLAG_DEFAULT},
    },
};

use crate::{
    env_file::{EnvFileManager, ENV_FILE_NAME},
    env_utils::{EnvUpdate, USER_VARIABLE_KEY},
};

#[allow(dead_code)]
const HOME_VARIABLE_KEY: &str = "HOME";
const SHELL_VARIABLE_KEY: &str = "SHELL";

pub struct EnvManager {
    env_variables: HashMap<String, String>,
    env_file_manager: EnvFileManager,
}

impl EnvManager {
    #[cfg(unix)]
    pub fn new() -> Result<Self, RomashError> {
        // Retrieve user data
        let result: Option<User> = User::from_uid(geteuid())?;

        if let Some(user_data) = result {
            let user = user_data.name.to_string();
            let home_dir = user_data.dir;
            let shell = user_data.shell.display().to_string();

            let env_file_path = home_dir.join(ENV_FILE_NAME);

            let env_file_manager = EnvFileManager::new(&env_file_path)?;

            let mut env_variables = env_file_manager.get_all_env_variables()?;
            env_variables.insert(USER_VARIABLE_KEY.to_string(), user);
            env_variables.insert(
                HOME_VARIABLE_KEY.to_string(),
                home_dir.display().to_string(),
            );
            env_variables.insert(SHELL_VARIABLE_KEY.to_string(), shell);

            Ok(Self {
                env_variables,
                env_file_manager,
            })
        } else {
            Err(RomashError::UserNotFound(geteuid().as_raw()))
        }
    }

    #[cfg(windows)]
    pub fn new() -> Result<Self, RomashError> {
        const MAX_PATH_LEN: usize = 256;
        const SHELL_ENV_STRING: PCWSTR = core::w!("%ComSpec%");
        const HOME_ENV_STRING: PCWSTR = core::w!("%USERPROFILE%");

        let home_dir = unsafe {
            // 2. Get Home Directory (The "Profile" folder)
            let path_ptr = SHGetKnownFolderPath(&FOLDERID_Profile, KF_FLAG_DEFAULT, None)?;
            path_ptr.to_string()?
        };

        let env_file_path = PathBuf::from(home_dir.as_str()).join(ENV_FILE_NAME);

        let env_file_manager = EnvFileManager::new(&env_file_path)?;
        let mut env_variables = env_file_manager.get_all_env_variables()?;

        unsafe {
            // 2. Get Username
            let mut name_buffer = [0u16; MAX_PATH_LEN];
            let mut name_len = name_buffer.len() as u32;
            let _ = GetUserNameW(Some(PWSTR(name_buffer.as_mut_ptr())), &mut name_len)?;

            let name = String::from_utf16_lossy(&name_buffer[..name_len as usize - 1]);
            env_variables.insert(USER_VARIABLE_KEY.to_string(), name);

            let shell_str_len = ExpandEnvironmentStringsW(SHELL_ENV_STRING, None);

            // 3. Get Shell (Usually %ComSpec% on Windows)
            let mut shell_buffer = vec![0u16; shell_str_len as usize];

            let _ = ExpandEnvironmentStringsW(SHELL_ENV_STRING, Some(&mut shell_buffer));

            let shell = String::from_utf16_lossy(&shell_buffer);
            env_variables.insert(SHELL_VARIABLE_KEY.to_string(), shell.to_string());

            // --- 5. Get Home Directory (Windows style %USERPROFILE%) ---
            let home_needed = ExpandEnvironmentStringsW(HOME_ENV_STRING, None);

            let mut home_buffer = vec![0u16; home_needed as usize];

            let _ = ExpandEnvironmentStringsW(HOME_ENV_STRING, Some(&mut home_buffer));

            let home = String::from_utf16_lossy(&home_buffer);
            env_variables.insert(HOME_VARIABLE_KEY.to_string(), home);
        }

        Ok(Self {
            env_variables,
            env_file_manager,
        })
    }

    pub fn get_value(&self, key: &str) -> Option<&str> {
        self.env_variables.get(key).map(|value| value.as_str())
    }

    pub fn update(
        &mut self,
        key: String,
        value: String,
        update_type: EnvUpdate,
    ) -> Result<(), RomashError> {
        let should_update = match self
            .env_variables
            .get(key.as_str())
            .map(|value| value.as_str())
        {
            Some(old_value) => value.as_str() != old_value,
            None => true,
        };

        if should_update {
            match update_type {
                EnvUpdate::Persistent => {
                    self.env_file_manager.update(key.as_str(), value.as_str())?;
                }
                EnvUpdate::Local => {}
            }

            self.env_variables.insert(key, value);
        }

        Ok(())
    }

    pub fn interpolate_env_variables(&self, input: &str) -> String {
        let input = input.replace('~', r"${HOME}");
        let mut input_string = input.to_string();
        let variable_names = util::extract_variable_names(&input);

        for (var, var_wrapped) in variable_names {
            let value = self.get_value(var).unwrap_or_default();

            input_string = input_string.replace(var_wrapped, value);
        }

        input_string
    }
}

#[cfg(test)]
#[path = "env_manager_tests.rs"]
mod tests;
