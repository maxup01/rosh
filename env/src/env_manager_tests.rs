use super::*;
use serial_test::serial;
use std::{fs::File, io::Write};
use tempfile::{NamedTempFile, tempdir};

#[cfg(windows)]
use windows::core::{self};

#[test]
fn test_env_manager_initialization_contains_system_vars() {
    // This test verifies that USER, HOME, and SHELL are automatically
    // added to the env_variables HashMap.
    let manager = EnvManager::new().expect("Should be able to read current system user");

    // With HashMap, we check .contains_key()
    assert!(manager.env_variables.contains_key("USER"));
    assert!(manager.env_variables.contains_key("HOME"));
    assert!(manager.env_variables.contains_key("SHELL"));

    // Verify values aren't empty strings
    assert!(!manager.env_variables.get("USER").unwrap().is_empty());
}

#[test]
fn test_env_manager_merges_file_and_system_vars() {
    // We use a temporary directory to avoid touching your real ~/.rmshsrc
    let dir = tempdir().unwrap();
    let fake_env_path = dir.path().join(".rmshsrc");

    // 1. Create a fake env file with a custom variable
    {
        let mut f = File::create(&fake_env_path).unwrap();
        writeln!(f, "CUSTOM_VAR=hello_world").unwrap();
        writeln!(f, "THEME=dark").unwrap();
    }

    // 2. Integration test: Loading file variables into the HashMap
    // (Simulating the logic inside EnvManager::new)
    let file_manager = EnvFileManager::new(&fake_env_path).unwrap();
    let mut vars = file_manager.get_all_env_variables().unwrap();

    // Insert system variables as the EnvManager does
    vars.insert("USER".to_string(), "test_user".to_string());

    // 3. Assertions using HashMap API
    assert_eq!(vars.get("CUSTOM_VAR").unwrap(), "hello_world");
    assert_eq!(vars.get("THEME").unwrap(), "dark");
    assert_eq!(vars.get("USER").unwrap(), "test_user");

    assert_eq!(vars.len(), 3);
}

#[test]
fn test_get_value_system_variables() {
    // 1. Initialize manager
    let manager = EnvManager::new().expect("Failed to initialize");

    // 2. Test that get_value retrieves the auto-inserted system variables
    // These should always exist because nix::unistd::User provides them
    assert!(manager.get_value("USER").is_some());
    assert!(manager.get_value("HOME").is_some());
    assert!(manager.get_value("SHELL").is_some());
}

#[test]
fn test_get_value_returns_none_for_missing_key() {
    let manager = EnvManager::new().expect("Failed to initialize");

    // 3. Test that a non-existent key returns None
    assert_eq!(manager.get_value("NON_EXISTENT_VARIABLE_XYZ"), None);
}

#[test]
fn test_get_value_custom_variable_from_file() {
    let dir = tempdir().unwrap();
    let fake_env_path = dir.path().join(".rmshsrc");

    // 1. Create a fake env file with a custom variable
    {
        let mut f = File::create(&fake_env_path).unwrap();
        writeln!(f, "EDITOR=vim").unwrap();
    }

    // 2. Since EnvManager::new() is hardcoded to use the real HOME,
    // we simulate the specific integration logic for get_value here.
    let file_manager = EnvFileManager::new(&fake_env_path).unwrap();
    let mut env_variables = file_manager.get_all_env_variables().unwrap();

    // Manual insert to simulate the EnvManager behavior
    env_variables.insert("USER".to_string(), "test_user".to_string());

    // Create a temporary mock of EnvManager to test get_value logic
    let manager = EnvManager {
        env_variables,
        env_file_manager: file_manager,
    };

    // 3. Assertions
    assert_eq!(manager.get_value("EDITOR"), Some("vim"));
    assert_eq!(manager.get_value("USER"), Some("test_user"));
}

#[test]
fn test_env_manager_update_persistent() {
    let dir = tempdir().unwrap();
    let fake_env_path = dir.path().join(".rmshsrc");
    let file_manager = EnvFileManager::new(&fake_env_path).unwrap();

    let mut manager = EnvManager {
        env_variables: HashMap::new(),
        env_file_manager: file_manager,
    };

    // Act: Update Persistently
    manager
        .update(
            "THEME".to_string(),
            "nord".to_string(),
            EnvUpdate::Persistent,
        )
        .expect("Update failed");

    // Assert: Check Memory
    assert_eq!(manager.get_value("THEME"), Some("nord"));

    // Assert: Check Disk (Reload from file manager to verify persistence)
    let disk_vars = manager.env_file_manager.get_all_env_variables().unwrap();
    assert_eq!(disk_vars.get("THEME").unwrap(), "nord");
}

#[test]
fn test_env_manager_update_local_only() {
    let dir = tempdir().unwrap();
    let fake_env_path = dir.path().join(".rmshsrc");
    let file_manager = EnvFileManager::new(&fake_env_path).unwrap();

    let mut manager = EnvManager {
        env_variables: HashMap::new(),
        env_file_manager: file_manager,
    };

    // Act: Update Locally
    manager
        .update(
            "SESSION_VAR".to_string(),
            "temp_value".to_string(),
            EnvUpdate::Local,
        )
        .unwrap();

    // Assert: Value exists in memory
    assert_eq!(manager.get_value("SESSION_VAR"), Some("temp_value"));

    // Assert: Value does NOT exist on disk
    let disk_vars = manager.env_file_manager.get_all_env_variables().unwrap();
    assert!(disk_vars.get("SESSION_VAR").is_none());
}

#[test]
fn test_env_manager_update_no_change_persistent() {
    let dir = tempdir().unwrap();
    let fake_env_path = dir.path().join(".rmshsrc");
    let file_manager = EnvFileManager::new(&fake_env_path).unwrap();

    let mut env_variables = HashMap::new();
    env_variables.insert("STAY".to_string(), "same".to_string());

    let mut manager = EnvManager {
        env_variables,
        env_file_manager: file_manager,
    };

    // If the value is the same, it shouldn't trigger a disk write error
    // or change the state.
    let result = manager.update(
        "STAY".to_string(),
        "same".to_string(),
        EnvUpdate::Persistent,
    );
    assert!(result.is_ok());
    assert_eq!(manager.get_value("STAY"), Some("same"));
}

#[test]
fn test_persistence_logic_overwriting_local() {
    let dir = tempdir().unwrap();
    let fake_env_path = dir.path().join(".rmshsrc");
    let file_manager = EnvFileManager::new(&fake_env_path).unwrap();

    let mut manager = EnvManager {
        env_variables: HashMap::new(),
        env_file_manager: file_manager,
    };

    // 1. Set a local variable
    manager
        .update("KEY".to_string(), "local".to_string(), EnvUpdate::Local)
        .unwrap();

    // 2. Overwrite it persistently
    manager
        .update(
            "KEY".to_string(),
            "persistent".to_string(),
            EnvUpdate::Persistent,
        )
        .unwrap();

    // 3. Verify both are now synced
    assert_eq!(manager.get_value("KEY"), Some("persistent"));
    let disk_vars = manager.env_file_manager.get_all_env_variables().unwrap();
    assert_eq!(disk_vars.get("KEY").unwrap(), "persistent");
}

// Helper to create a manager with a temp file
#[cfg(unix)]
fn setup_test_env_for_interpolation() -> (EnvManager, NamedTempFile) {
    // 1. Create a temporary file
    let mut temp_file = NamedTempFile::new().unwrap();

    // 2. Write some initial variables to it (adjust format to match your EnvFileManager)
    writeln!(temp_file, "CUSTOM_VAR=hello_world").unwrap();
    writeln!(temp_file, "APP_MODE=debug").unwrap();

    // 3. Manually construct EnvManager to bypass the hardcoded HOME/USER logic in new()
    // Or, if your EnvFileManager::new takes a path:
    let path = temp_file.path();
    let file_manager = EnvFileManager::new(path).unwrap();
    let mut vars = file_manager.get_all_env_variables().unwrap();

    let result: Option<User> =
        User::from_uid(geteuid()).expect("Failed to retrieve user information");
    let user = result.expect("Failed to retrieve user information");

    // Inject mock system variables to avoid geuid() calls during tests
    vars.insert("USER".to_string(), "test_user".to_string());
    vars.insert(
        HOME_VARIABLE_KEY.to_string(),
        user.dir.display().to_string(),
    );

    let manager = EnvManager {
        env_variables: vars,
        env_file_manager: file_manager,
    };

    (manager, temp_file)
}

#[cfg(windows)]
fn setup_test_env_for_interpolation() -> (EnvManager, NamedTempFile) {
    const USER_VARIABLE_KEY: &str = "USER";
    const SHELL_VARIABLE_KEY: &str = "SHELL";
    const HOME_VARIABLE_KEY: &str = "HOME";
    const SHELL_ENV_STRING: PCWSTR = core::w!("%ComSpec%");

    // 1. Create a temporary file
    let mut temp_file = NamedTempFile::new().unwrap();

    // 2. Write initial variables
    writeln!(temp_file, "CUSTOM_VAR=hello_world").unwrap();
    writeln!(temp_file, "APP_MODE=debug").unwrap();

    let path = temp_file.path();
    let file_manager = EnvFileManager::new(path).unwrap();
    let mut vars = file_manager.get_all_env_variables().unwrap();

    unsafe {
        // --- 3. Get Shell (%ComSpec%) ---
        // First call to get size (includes null terminator)
        let shell_needed = ExpandEnvironmentStringsW(SHELL_ENV_STRING, None);
        let mut shell_buffer = vec![0u16; shell_needed as usize];

        // Second call to fill buffer
        let result_len = ExpandEnvironmentStringsW(SHELL_ENV_STRING, Some(&mut shell_buffer));

        if result_len > 0 {
            // result_len includes null terminator; slice it off
            let shell = String::from_utf16_lossy(&shell_buffer[..result_len as usize - 1]);
            vars.insert(SHELL_VARIABLE_KEY.to_string(), shell);
        }

        // --- 4. Get Home Directory (Windows style %USERPROFILE%) ---
        let home_needed = ExpandEnvironmentStringsW(core::w!("%USERPROFILE%"), None);
        let mut home_buffer = vec![0u16; home_needed as usize];
        let h_len = ExpandEnvironmentStringsW(core::w!("%USERPROFILE%"), Some(&mut home_buffer));

        if h_len > 0 {
            let home = String::from_utf16_lossy(&home_buffer[..h_len as usize - 1]);
            vars.insert(HOME_VARIABLE_KEY.to_string(), home);
        }

        vars.insert(USER_VARIABLE_KEY.to_string(), "test_user".to_string());
    }

    let manager = EnvManager {
        env_variables: vars,
        env_file_manager: file_manager,
    };

    (manager, temp_file)
}

#[test]
#[serial(env_file)]
fn test_interpolation_with_temp_file_data() {
    let (manager, _file) = setup_test_env_for_interpolation();

    // Test variable from temp file
    let input = "Mode is ${APP_MODE}";
    assert_eq!(manager.interpolate_env_variables(input), "Mode is debug");

    // Test injected system variable
    let input_user = "Hello ${USER}";
    assert_eq!(
        manager.interpolate_env_variables(input_user),
        "Hello test_user"
    );
}

#[test]
#[serial(env_file)]
fn test_interpolate_home_directory_expansion() {
    // 1. Setup a manager with a known HOME variable
    let (manager, _) = setup_test_env_for_interpolation();

    let home_dir = manager
        .get_value(HOME_VARIABLE_KEY)
        .expect("HOME SHOULD BE RETURNED");
    let documents_dir = format!("{}/Documents", home_dir);

    // 2. Test expansion at the start of a path
    let input = "~/Documents";
    let input = manager.interpolate_env_variables(input);
    assert_eq!(input.as_str(), documents_dir.as_str());

    let downloads_result = format!("file is in {}/downloads", home_dir);

    // 3. Test expansion inside a string
    let input_mid = "file is in ~/downloads";
    let input_mid = manager.interpolate_env_variables(input_mid);
    assert_eq!(input_mid.as_str(), downloads_result.as_str());
}

#[test]
#[serial(env_file)]
fn test_update_writes_to_temp_file() {
    let (mut manager, _file) = setup_test_env_for_interpolation();

    // Update a value
    manager
        .update(
            "APP_MODE".to_string(),
            "production".to_string(),
            EnvUpdate::Persistent,
        )
        .unwrap();

    // Check memory
    assert_eq!(manager.get_value("APP_MODE"), Some("production"));

    // Check that interpolation uses the new value
    let result = manager.interpolate_env_variables("Current: ${APP_MODE}");
    assert_eq!(result, "Current: production");
}

