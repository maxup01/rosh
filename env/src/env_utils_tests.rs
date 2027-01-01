use super::*;

#[test]
fn test_env_update_variants_are_exhaustive() {
    let variants = [EnvUpdate::Persistent, EnvUpdate::Local];

    for variant in variants {
        match variant {
            EnvUpdate::Persistent => {}
            EnvUpdate::Local => {}
        }
    }
}

#[test]
fn test_env_update_equality() {
    assert_eq!(EnvUpdate::Persistent, EnvUpdate::Persistent);
    assert_eq!(EnvUpdate::Local, EnvUpdate::Local);
    assert_ne!(EnvUpdate::Persistent, EnvUpdate::Local);
}

#[test]
fn test_env_update_debug_format() {
    assert_eq!(format!("{:?}", EnvUpdate::Persistent), "Persistent");
    assert_eq!(format!("{:?}", EnvUpdate::Local), "Local");
}

#[test]
fn test_user_variable_key_value() {
    assert_eq!(USER_VARIABLE_KEY, "USER");
}
