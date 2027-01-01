use super::*;

#[cfg(unix)]
#[test]
fn test_variants_are_exhaustive_unix() {
    let variants = [
        RomashError::Unix(nix::Error::ENOENT),
        RomashError::UserNotFound(0),
        RomashError::IO(io::Error::other("test")),
        RomashError::PathAboveRoot,
    ];

    for variant in variants {
        match variant {
            RomashError::Unix(_) => {}
            RomashError::UserNotFound(_) => {}
            RomashError::IO(_) => {}
            RomashError::PathAboveRoot => {}
        }
    }
}

#[cfg(windows)]
#[test]
fn test_variants_are_exhaustive_windows() {
    let variants = [
        RomashError::Windows(windows::core::Error::from_hresult(windows::core::HRESULT(
            -2147467259,
        ))),
        RomashError::UserNotFound("test_user".to_string()),
        RomashError::FromUtf16(String::from_utf16(&[0xD800]).unwrap_err()),
        RomashError::IO(io::Error::other("test")),
        RomashError::PathAboveRoot,
    ];

    for variant in variants {
        match variant {
            RomashError::Windows(_) => {}
            RomashError::UserNotFound(_) => {}
            RomashError::FromUtf16(_) => {}
            RomashError::IO(_) => {}
            RomashError::PathAboveRoot => {}
        }
    }
}

#[test]
fn test_io_error_display() {
    let error = RomashError::IO(io::Error::other("disk on fire"));

    assert_eq!(error.to_string(), "io error: disk on fire");
}

#[test]
fn test_path_above_root_display() {
    assert_eq!(
        RomashError::PathAboveRoot.to_string(),
        "path escapes root: cannot go above '/' with '..'"
    );
}

#[test]
fn test_from_io_error() {
    let error: RomashError = io::Error::new(io::ErrorKind::NotFound, "missing").into();

    match error {
        RomashError::IO(inner) => assert_eq!(inner.kind(), io::ErrorKind::NotFound),
        other => panic!("Expected IO variant, got {:?}", other),
    }
}

#[test]
fn test_question_mark_converts_io_error() {
    fn fails() -> Result<(), RomashError> {
        Err(io::Error::other("propagated"))?;
        Ok(())
    }

    assert!(matches!(fails(), Err(RomashError::IO(_))));
}

#[cfg(unix)]
#[test]
fn test_unix_error_display() {
    let error = RomashError::Unix(nix::Error::ENOENT);

    assert_eq!(
        error.to_string(),
        format!("unix error: {}", nix::Error::ENOENT)
    );
}

#[cfg(unix)]
#[test]
fn test_from_nix_error() {
    let error: RomashError = nix::Error::EACCES.into();

    match error {
        RomashError::Unix(inner) => assert_eq!(inner, nix::Error::EACCES),
        other => panic!("Expected Unix variant, got {:?}", other),
    }
}

#[cfg(unix)]
#[test]
fn test_user_not_found_display_unix() {
    let error = RomashError::UserNotFound(1000);

    assert_eq!(error.to_string(), "no user entry found for uid 1000");
}

#[cfg(windows)]
#[test]
fn test_windows_error_display() {
    let inner = windows::core::Error::from_hresult(windows::core::HRESULT(-2147467259));
    let expected = format!("windows error: {}", inner);
    let error = RomashError::Windows(inner);

    assert_eq!(error.to_string(), expected);
}

#[cfg(windows)]
#[test]
fn test_from_windows_error() {
    let hresult = windows::core::HRESULT(-2147467259);
    let error: RomashError = windows::core::Error::from_hresult(hresult).into();

    match error {
        RomashError::Windows(inner) => assert_eq!(inner.code(), hresult),
        other => panic!("Expected Windows variant, got {:?}", other),
    }
}

#[cfg(windows)]
#[test]
fn test_user_not_found_display_windows() {
    let error = RomashError::UserNotFound("test_user".to_string());

    assert_eq!(error.to_string(), "no user entry found with name test_user");
}

#[cfg(windows)]
#[test]
fn test_from_utf16_error() {
    let inner = String::from_utf16(&[0xD800]).unwrap_err();
    let expected = format!("invalid UTF-16: {}", inner);
    let error: RomashError = inner.into();

    assert!(matches!(error, RomashError::FromUtf16(_)));
    assert_eq!(error.to_string(), expected);
}
