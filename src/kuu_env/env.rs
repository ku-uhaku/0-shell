use std::env;

#[derive(Debug)]
pub struct KuuEnv {
    pub variables: Vec<(String, String)>,
}

impl KuuEnv {
    pub fn new() -> Self {
        Self {
            variables: env::vars().collect(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.variables
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, value)| value)
    }
}