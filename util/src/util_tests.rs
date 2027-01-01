use super::*;
use std::env;
use tempfile::NamedTempFile;

const APPROPRIATE_CHARACTER_SEQUENCE: &str = "ls";
const MALICIOUS_CHARACTER_SEQUENCE: &str = "ls\0-l";

#[test]
#[should_panic(expected = "Character sequence contains null terminator")]
fn test_cstring_conversion_panic_on_null_byte() {
    character_sequence_to_cstring(Cow::from(MALICIOUS_CHARACTER_SEQUENCE));
}

#[test]
fn test_cstring_conversion_no_panic() {
    character_sequence_to_cstring(Cow::from(APPROPRIATE_CHARACTER_SEQUENCE));
}

#[test]
fn test_extract_single_variable() {
    let input = "Hello ${name}";
    let result = extract_variable_names(input);
    // Expecting: (name, full_match)
    assert_eq!(result, vec![("name", "${name}")]);
}

#[test]
fn test_extract_multiple_variables() {
    let input = "Move ${file} from ${source} to ${destination}";
    let result = extract_variable_names(input);
    assert_eq!(
        result,
        vec![
            ("file", "${file}"),
            ("source", "${source}"),
            ("destination", "${destination}")
        ]
    );
}

#[test]
fn test_no_variables() {
    let input = "This string has no variables.";
    let result = extract_variable_names(input);
    assert!(result.is_empty());
}

#[test]
fn test_empty_variable_brackets() {
    let input = "Empty bracket ${}";
    let result = extract_variable_names(input);
    assert!(result.is_empty());
}

#[test]
fn test_variables_with_special_characters() {
    let input = "User: ${user_id}, Path: ${sys.temp}";
    let result = extract_variable_names(input);
    assert_eq!(
        result,
        vec![
            ("user_id", "${user_id}"),
            ("sys.temp", "${sys.temp}")
        ]
    );
}

#[test]
fn test_parse_persist_declaration_valid() {
    let input = "persist API_KEY = \"12345\"";
    let result = parse_declarated_variable(input);
    // Note: Adjusting to match your return type Option<(String, String)>
    assert_eq!(result, Some(("API_KEY".to_string(), "12345".to_string())));
}

#[test]
fn test_parse_persist_with_underscores() {
    let input = "persist DB_PASSWORD = \"admin_pass_99\"";
    let result = parse_declarated_variable(input);
    assert_eq!(result, Some(("DB_PASSWORD".to_string(), "admin_pass_99".to_string())));
}

#[test]
fn test_parse_persist_no_spaces() {
    // Ensuring the regex \s* handles compact syntax
    let input = "persist KEY=\"value\"";
    let result = parse_declarated_variable(input);
    assert_eq!(result, Some(("KEY".to_string(), "value".to_string())));
}

#[test]
fn test_parse_persist_invalid_names() {
    // Should fail if variable starts with a number or has lowercase (per your regex)
    assert!(parse_declarated_variable("persist 1VAR = \"val\"").is_none());
    assert!(parse_declarated_variable("persist lowercase = \"val\"").is_none());
}

#[test]
fn test_parse_persist_malformed_quotes() {
    // Should fail if quotes are missing or unmatched
    assert!(parse_declarated_variable("persist VAR = value").is_none());
    assert!(parse_declarated_variable("persist VAR = \"value").is_none());
}

#[test]
fn test_get_process_current_directory_is_valid() {
    let result = get_process_current_directory();
    
    // Assert the result is Ok
    assert!(result.is_ok(), "Failed to get the current directory/path");
    
    let path = result.unwrap();
    
    // Assert the path actually exists on the filesystem
    assert!(path.exists(), "Returned path does not exist: {:?}", path);
}

#[test]
fn test_get_process_current_directory_absolute() {
    let path = get_process_current_directory().expect("Should return a path");
    
    // The current directory/executable path should always be absolute
    assert!(path.is_absolute(), "Path should be absolute: {:?}", path);
}

#[cfg(unix)]
#[test]
fn test_unix_cwd_matches_std() {
    // On Unix, your function uses getcwd(), which should match Rust's std::env::current_dir()
    let expected = std::env::current_dir().expect("std could not get current_dir");
    let actual = get_process_current_directory().expect("function failed");
    
    assert_eq!(actual, expected);
}

#[cfg(unix)]
#[test]
fn test_is_directory_true() {
    // A standard directory mode (octal 040755)
    // 040000 (dir) + 0755 (permissions)
    let dir_mode = 0o040755;
    assert!(is_directory(dir_mode), "Should identify directory with permissions");
        
    // Pure directory bit without permissions
    let pure_dir = 0o040000;
    assert!(is_directory(pure_dir), "Should identify pure directory bit");
}

#[cfg(unix)]
#[test]
fn test_is_directory_false_for_files() {
    // A regular file mode (octal 0100644)
    // 0100000 (file) + 0644 (permissions)
    let file_mode = 0o100644;
    assert!(!is_directory(file_mode), "A regular file is not a directory");
}

#[cfg(unix)]
#[test]
fn test_is_directory_false_for_other_types() {
    // A symbolic link (octal 0120000)
    let symlink_mode = 0o120000;
    assert!(!is_directory(symlink_mode), "A symlink is not a directory");
        
    // A character device (octal 0020000)
    let char_dev = 0o020666;
    assert!(!is_directory(char_dev), "A character device is not a directory");
}

#[test]
fn test_change_process_directory_success() {
    // 1. Store original directory to restore later
    let original_dir = env::current_dir().unwrap();
    
    // 2. Create a temporary directory to switch into
    let temp_dir = tempfile::tempdir().unwrap();
    let target_path = temp_dir.path();

    // 3. Perform the change
    let result = change_process_directory(target_path);
    assert!(result.is_ok(), "Failed to change directory");

    // 4. Verify we are actually there
    let new_dir = env::current_dir().unwrap();
    
    // Note: On some systems (like macOS), temp paths are symlinked, 
    // so we use canonicalize to compare absolute paths accurately.
    assert_eq!(
        new_dir.canonicalize().unwrap(), 
        target_path.canonicalize().unwrap()
    );

    // 5. Restore original state so other tests don't break
    let _ = change_process_directory(&original_dir);
}

#[test]
fn test_change_process_directory_fails_on_file() {
    let temp_file = NamedTempFile::new().unwrap();
    let path = temp_file.path();

    // Attempting to "cd" into a file should return Err
    let result = change_process_directory(path);
    assert!(result.is_err(), "Should not be able to change directory to a file");
}

#[test]
fn test_change_process_directory_fails_nonexistent() {
    let non_existent = Path::new("this_path_really_should_not_exist_12345");
    
    let result = change_process_directory(non_existent);
    assert!(result.is_err(), "Should fail for non-existent paths");
}