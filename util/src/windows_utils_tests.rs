use super::*;
use std::fs;
use std::io::Read;
use std::process::Command;
use std::env;

#[test]
fn test_get_file_handle_creates_file() {
    let temp_dir = env::temp_dir();
    let test_file = temp_dir.join("test_create.log");
    
    // Ensure file doesn't exist
    if test_file.exists() {
        fs::remove_file(&test_file).unwrap();
    }

    let handle = get_file_handle(&test_file);
    assert!(handle.is_ok());
    assert!(test_file.exists(), "File should have been created");

    // Clean up
    drop(handle);
    fs::remove_file(test_file).unwrap();
}

#[test]
fn test_get_file_handle_truncates_existing() {
    let temp_dir = env::temp_dir();
    let test_file = temp_dir.join("test_truncate.log");

    // Pre-fill the file with data
    fs::write(&test_file, "old data").unwrap();

    // Opening with truncate(true) should clear it
    let handle = get_file_handle(&test_file).expect("Failed to get handle");
    
    // Drop the handle to ensure buffers are flushed/closed
    drop(handle);

    let metadata = fs::metadata(&test_file).unwrap();
    assert_eq!(metadata.len(), 0, "File should have been truncated to 0 bytes");

    fs::remove_file(test_file).unwrap();
}

#[test]
fn test_stdio_redirection_works() {
    let temp_dir = env::temp_dir();
    let test_file = temp_dir.join("test_output.txt");

    // 1. Get the Stdio handle
    let stdio = get_file_handle(&test_file).expect("Failed to get handle");

    // 2. Spawn a simple windows command (cmd /c echo) 
    // and attach our Stdio to its stdout
    let status = Command::new("cmd")
        .args(["/C", "echo", "hello_romash"])
        .stdout(stdio)
        .status()
        .expect("Failed to execute command");

    assert!(status.success());

    // 3. Read the file to see if the output landed there
    let mut content = String::new();
    let mut f = fs::File::open(&test_file).unwrap();
    f.read_to_string(&mut content).unwrap();

    assert!(content.contains("hello_romash"), "Redirection failed to write to file");

    fs::remove_file(test_file).unwrap();
}
