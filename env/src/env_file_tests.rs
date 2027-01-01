use super::*;
use std::io::Write;
use tempfile::NamedTempFile;
use serial_test::serial;

#[test]
#[serial(env_file)]
fn test_create_env_file_success() {
    // Create a temporary file path
    let temp_file = NamedTempFile::new().unwrap();
    let path = temp_file.path();

    // Test the manager
    let manager = EnvFileManager::new(path);
        
    assert!(manager.is_ok(), "Manager should be created successfully");
        
    // Verify the file exists on disk
    assert!(path.exists());
}

#[test]
#[serial(env_file)]
fn test_fails_on_invalid_path() {
    // Use a path that is impossible to create (directory doesn't exist)
    let invalid_path = Path::new("/this/path/does/not/exist/env_file");
        
    let manager = EnvFileManager::new(invalid_path);
        
    assert!(manager.is_err(), "Should return an error for invalid paths");
}

#[test]
#[serial(env_file)]
fn test_opens_existing_file() {
    let mut temp_file = NamedTempFile::new().unwrap();
        
    // Write something to the file first
    writeln!(temp_file, "KEY=VALUE").unwrap();
        
    let path = temp_file.path();
    let manager = EnvFileManager::new(path);
        
    assert!(manager.is_ok());
        
    // Verify metadata to ensure it's the same file
    let metadata = manager.unwrap().file.metadata().unwrap();
    assert!(metadata.is_file());
}

#[test]
#[serial(env_file)]
fn test_get_all_env_variables_parsing() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "# This is a comment").unwrap();
    writeln!(temp_file, "USER=admin").unwrap();
    writeln!(temp_file, "  PORT = 8080  ").unwrap();
    writeln!(temp_file, "EMPTY_VAL=").unwrap();

    let manager = EnvFileManager::new(temp_file.path()).unwrap();
    let vars = manager.get_all_env_variables().expect("Should parse successfully");

    assert_eq!(vars.len(), 3);
    
    // Test HashMap keys directly
    assert_eq!(vars.get("USER").unwrap(), "admin");
    assert_eq!(vars.get("PORT").unwrap(), "8080");
    assert_eq!(vars.get("EMPTY_VAL").unwrap(), "");
}

#[test]
#[serial(env_file)]
fn test_multiple_reads_work() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "A=B").unwrap();

    let manager = EnvFileManager::new(temp_file.path()).unwrap();

    // First read: Cursor moves to end of file
    let first = manager.get_all_env_variables().unwrap();
    assert_eq!(first.get("A").unwrap(), "B");

    // Second read: Should still work because of rewind()
    let second = manager.get_all_env_variables().unwrap();
    assert_eq!(second.get("A").unwrap(), "B", "Should find variables on second read");
}

#[test]
#[serial(env_file)]
fn test_update_existing_variable() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "DATABASE_URL=old_url").unwrap();
    let path = temp_file.path();

    let mut manager = EnvFileManager::new(path).unwrap();
    manager.update("DATABASE_URL", "new_url").expect("Update should succeed");

    let vars = manager.get_all_env_variables().unwrap();
    
    // HashMap makes this very simple:
    assert_eq!(vars.get("DATABASE_URL").unwrap(), "new_url");
}

#[test]
#[serial(env_file)]
fn test_update_adds_new_variable() {
    let temp_file = NamedTempFile::new().unwrap();
    let path = temp_file.path();
    let mut manager = EnvFileManager::new(path).unwrap();

    manager.update("NEW_KEY", "NEW_VALUE").expect("Should add new variable");

    let vars = manager.get_all_env_variables().unwrap();
    assert_eq!(vars.len(), 1);
    assert_eq!(vars.get("NEW_KEY").unwrap(), "NEW_VALUE");
}

#[test]
#[serial(env_file)]
fn test_update_preserves_other_variables() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "KEEP_ME=safe").unwrap();
    writeln!(temp_file, "CHANGE_ME=old").unwrap();
    let path = temp_file.path();

    let mut manager = EnvFileManager::new(path).unwrap();
    manager.update("CHANGE_ME", "new").expect("Update should succeed");

    let vars = manager.get_all_env_variables().unwrap();
    assert_eq!(vars.len(), 2);
    
    assert_eq!(vars.get("KEEP_ME").unwrap(), "safe");
    assert_eq!(vars.get("CHANGE_ME").unwrap(), "new");
}