use super::*;

#[cfg(unix)]
#[test]
fn test_variants_are_exhaustive_unix() {
    let variants = [
        RoshError::Unix(nix::Error::ENOENT),
        RoshError::UserNotFound(0),
        RoshError::IO(io::Error::other("test")),
        RoshError::PathAboveRoot,
    ];

    for variant in variants {
        match variant {
            RoshError::Unix(_) => {}
            RoshError::UserNotFound(_) => {}
            RoshError::IO(_) => {}
            RoshError::PathAboveRoot => {}
        }
    }
}

#[cfg(windows)]
#[test]
fn test_variants_are_exhaustive_windows() {
    let variants = [
        RoshError::Windows(windows::core::Error::from_hresult(windows::core::HRESULT(
            -2147467259,
        ))),
        RoshError::UserNotFound("test_user".to_string()),
        RoshError::FromUtf16(String::from_utf16(&[0xD800]).unwrap_err()),
        RoshError::IO(io::Error::other("test")),
        RoshError::PathAboveRoot,
    ];

    for variant in variants {
        match variant {
            RoshError::Windows(_) => {}
            RoshError::UserNotFound(_) => {}
            RoshError::FromUtf16(_) => {}
            RoshError::IO(_) => {}
            RoshError::PathAboveRoot => {}
        }
    }
}

#[test]
fn test_io_error_display() {
    let error = RoshError::IO(io::Error::other("disk on fire"));

    assert_eq!(error.to_string(), "io error: disk on fire");
}

#[test]
fn test_path_above_root_display() {
    assert_eq!(
        RoshError::PathAboveRoot.to_string(),
        "path escapes root: cannot go above '/' with '..'"
    );
}

#[test]
fn test_from_io_error() {
    let error: RoshError = io::Error::new(io::ErrorKind::NotFound, "missing").into();

    match error {
        RoshError::IO(inner) => assert_eq!(inner.kind(), io::ErrorKind::NotFound),
        other => panic!("Expected IO variant, got {:?}", other),
    }
}

#[test]
fn test_question_mark_converts_io_error() {
    fn fails() -> Result<(), RoshError> {
        Err(io::Error::other("propagated"))?;
        Ok(())
    }

    assert!(matches!(fails(), Err(RoshError::IO(_))));
}

#[cfg(unix)]
#[test]
fn test_unix_error_display() {
    let error = RoshError::Unix(nix::Error::ENOENT);

    assert_eq!(
        error.to_string(),
        format!("unix error: {}", nix::Error::ENOENT)
    );
}

#[cfg(unix)]
#[test]
fn test_from_nix_error() {
    let error: RoshError = nix::Error::EACCES.into();

    match error {
        RoshError::Unix(inner) => assert_eq!(inner, nix::Error::EACCES),
        other => panic!("Expected Unix variant, got {:?}", other),
    }
}

#[cfg(unix)]
#[test]
fn test_user_not_found_display_unix() {
    let error = RoshError::UserNotFound(1000);

    assert_eq!(error.to_string(), "no user entry found for uid 1000");
}

#[cfg(windows)]
#[test]
fn test_windows_error_display() {
    let inner = windows::core::Error::from_hresult(windows::core::HRESULT(-2147467259));
    let expected = format!("windows error: {}", inner);
    let error = RoshError::Windows(inner);

    assert_eq!(error.to_string(), expected);
}

#[cfg(windows)]
#[test]
fn test_from_windows_error() {
    let hresult = windows::core::HRESULT(-2147467259);
    let error: RoshError = windows::core::Error::from_hresult(hresult).into();

    match error {
        RoshError::Windows(inner) => assert_eq!(inner.code(), hresult),
        other => panic!("Expected Windows variant, got {:?}", other),
    }
}

#[cfg(windows)]
#[test]
fn test_user_not_found_display_windows() {
    let error = RoshError::UserNotFound("test_user".to_string());

    assert_eq!(error.to_string(), "no user entry found with name test_user");
}

#[cfg(windows)]
#[test]
fn test_from_utf16_error() {
    let inner = String::from_utf16(&[0xD800]).unwrap_err();
    let expected = format!("invalid UTF-16: {}", inner);
    let error: RoshError = inner.into();

    assert!(matches!(error, RoshError::FromUtf16(_)));
    assert_eq!(error.to_string(), expected);
}
