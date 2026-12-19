use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KuuError(pub &'static str);

impl fmt::Display for KuuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for KuuError {}
