use std::env;

#[derive(Debug)]
pub struct KuuEnv {
    pub key: String,
    pub value: String,
}

impl KuuEnv {
    pub fn new(key: String, value: String) -> Self {
        Self { key, value }
    }
}

pub fn get_env() -> Vec<KuuEnv> {
    env::vars()
        .map(|(key, value)| KuuEnv::new(key, value))
        .collect()
}

pub fn get_env_value(key: &str) -> Option<String> {
    env::var(key).ok()
}
