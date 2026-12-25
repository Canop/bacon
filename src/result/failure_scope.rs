use serde::{
    Deserialize,
    Serialize,
};

/// What a failure is about
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum FailureScope {
    /// a test, eg "tests::overflow"
    Test(String),
    /// a test target, as a cargo selector, eg "--lib" or "--bin bacon",
    /// when the failing test isn't known
    Target(String),
}

impl FailureScope {
    pub fn test_name(&self) -> Option<&str> {
        match self {
            Self::Test(name) => Some(name),
            Self::Target(_) => None,
        }
    }
}
