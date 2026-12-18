#[derive(Debug, Default)]
pub struct KuuParse;

impl KuuParse {
    pub fn new() -> Self {
        Self
    }

    pub fn run(&self, input: &str) {
        println!("You entered: {}", input);
    }
}