use super::*;
use std::{
    fs::File,
    io::{Read, Write},
    os::fd::{AsRawFd, FromRawFd}
};
use tempfile::NamedTempFile;

#[test]
fn test_attach_file_to_fd_creates_and_writes() {
    // 1. Create a temporary file to act as our target
    let temp_file = NamedTempFile::new().unwrap();
    let path = temp_file.path();

    // 2. Create a "dummy" FD that we want to redirect
    // We'll use a pipe so we have a valid FD to overwrite
    let (_reader, writer) = os_pipe::pipe().unwrap();
    let mut target_fd: OwnedFd = writer.into();

    // 3. Call the function
    attach_file_to_fd(path, &mut target_fd).expect("Failed to attach file to FD");

    // 4. Write to the redirected FD
    // We convert it to a File temporarily to use the Write trait
    let mut file_stream = unsafe { File::from_raw_fd(target_fd.as_raw_fd()) };
    writeln!(file_stream, "test data").unwrap();
    
    // Explicitly flush and forget so we don't close the FD prematurely
    file_stream.flush().unwrap();
    std::mem::forget(file_stream); 

    // 5. Verify the file contains the data
    let mut content = String::new();
    let mut f = File::open(path).unwrap();
    f.read_to_string(&mut content).unwrap();
    
    assert_eq!(content.trim(), "test data");
}

#[test]
fn test_attach_file_to_fd_truncates_existing() {
    let temp_file = NamedTempFile::new().unwrap();
    let path = temp_file.path();

    // Write initial data
    {
        let mut f = File::create(path).unwrap();
        f.write_all(b"old data").unwrap();
    }

    let (_reader, writer) = os_pipe::pipe().unwrap();
    let mut target_fd: OwnedFd = writer.into();

    // Attach (should truncate)
    attach_file_to_fd(path, &mut target_fd).unwrap();

    // Write new data
    let mut file_stream = unsafe { File::from_raw_fd(target_fd.as_raw_fd()) };
    file_stream.write_all(b"new").unwrap();
    std::mem::forget(file_stream);

    let mut content = String::new();
    let mut f = File::open(path).unwrap();
    f.read_to_string(&mut content).unwrap();
    
    // If truncation worked, "old data" is gone
    assert_eq!(content, "new");
}

#[test]
fn test_attach_file_to_fd_fails_on_directory() {
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path();

    let (_reader, writer) = os_pipe::pipe().unwrap();
    let mut target_fd: OwnedFd = writer.into();

    let result = attach_file_to_fd(path, &mut target_fd);
    assert!(result.is_err(), "Should fail when path is a directory");
}