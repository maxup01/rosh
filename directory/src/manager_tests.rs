use super::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_new_manager() {
    let initial_path = PathBuf::from("/tmp");
    let manager = DirectoryManager::new(initial_path.clone());
    assert_eq!(manager.path(), initial_path);
}

#[test]
fn test_absolute_path_change() {
    // Create a temp directory to act as our root/target
    let tmp = tempdir().unwrap();
    let target_path = tmp.path().to_path_buf();
    
    let mut manager = DirectoryManager::new(PathBuf::from("/"));
    
    // Test changing to an absolute path
    let result = manager.change_directory(target_path.to_str().unwrap());
    
    assert!(result.is_ok());
    assert_eq!(manager.path(), target_path);
}

#[test]
fn test_relative_path_traversal() {
    let tmp = tempdir().unwrap();
    let subdir_path = tmp.path().join("projects");
    fs::create_dir(&subdir_path).unwrap();

    // Start manager at the temp root
    let mut manager = DirectoryManager::new(tmp.path().to_path_buf());

    // Move down into "projects"
    let res_down = manager.change_directory("projects");
    assert!(res_down.is_ok());
    assert_eq!(manager.path(), subdir_path);

    // Move back up using ".."
    let res_up = manager.change_directory("..");
    assert!(res_up.is_ok());
    assert_eq!(manager.path(), tmp.path());
}

#[test]
fn test_complex_relative_path() {
    let tmp = tempdir().unwrap();
    let a = tmp.path().join("a");
    let b = a.join("b");
    fs::create_dir_all(&b).unwrap();

    let mut manager = DirectoryManager::new(tmp.path().to_path_buf());

    // Test a path with mixed "." and ".." and multiple segments
    // Path: a/b/.././b -> should resolve to tmp/a/b
    let result = manager.change_directory("a/b/.././b");
    
    assert!(result.is_ok());
    assert_eq!(manager.path(), b);
}

#[test]
fn test_cd_into_file_fails() {
    let tmp = tempdir().unwrap();
    let file_path = tmp.path().join("not_a_dir.txt");
    fs::File::create(&file_path).unwrap();

    let mut manager = DirectoryManager::new(tmp.path().to_path_buf());

    // Should fail because it's a file, not a directory
    let result = manager.change_directory("not_a_dir.txt");
    
    assert!(result.is_err());
    // Path should not have changed
    assert_eq!(manager.path(), tmp.path());
}

#[test]
fn test_non_existent_directory_fails() {
    let tmp = tempdir().unwrap();
    let mut manager = DirectoryManager::new(tmp.path().to_path_buf());

    let result = manager.change_directory("ghost_folder");
    
    assert!(result.is_err());
}

#[test]
fn test_root_pop_error() {
    // Start at the real system root
    let mut manager = DirectoryManager::new(PathBuf::from("/"));
    
    // Trying to go above root should return Err(()) based on your logic
    let result = manager.change_directory("..");
    
    assert!(result.is_err());
}

#[test]
#[cfg(unix)]
fn test_is_absolute_unix() {
    assert!(DirectoryManager::is_absolute("/home/user"), "Unix absolute path should start with /");
    assert!(DirectoryManager::is_absolute("/"), "Root should be absolute");
    assert!(!DirectoryManager::is_absolute("relative/path"), "Relative path should not be absolute");
    assert!(!DirectoryManager::is_absolute("./path"), "Current dir path should not be absolute");
}

#[test]
#[cfg(windows)]
fn test_is_absolute_windows() {
    // Matches your specific regex: Letter + Colon + Forward Slash + End of String
    assert!(DirectoryManager::is_absolute("C:/"), "C:/ should be recognized as absolute root");
    assert!(DirectoryManager::is_absolute("z:/"), "Lowercase drive letters should work");
        
    // Negative cases based on your current regex r"[a-zA-Z]:/$"
    assert!(!DirectoryManager::is_absolute("C:"), "Missing slash should be false");
    assert!(!DirectoryManager::is_absolute("/"), "Unix root on Windows should be false");
    assert!(!DirectoryManager::is_absolute("C:/Windows"), "Your regex currently fails if text follows the slash");
    assert!(!DirectoryManager::is_absolute("relative/path"), "Relative paths should be false");
}
