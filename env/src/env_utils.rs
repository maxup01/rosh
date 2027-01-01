#[derive(PartialEq, Eq, Debug)]
pub enum EnvUpdate {
    Persistent,
    Local,
}

pub const USER_VARIABLE_KEY: &str = "USER";

#[cfg(test)]
#[path = "env_utils_tests.rs"]
mod tests;
