mod read;
mod parse;
pub mod lexer;
pub mod token;

use read::KuuInput;
use parse::KuuParse;

#[derive(Debug, Default)]
pub struct KuuParser;

impl KuuParser {
    pub fn new() -> Self {
        Self
    }

    pub fn run(&self) -> std::io::Result<()> {
        let input = KuuInput::new();
        let parser = KuuParse::new();

        input.run(|line| parser.run(line))
    }
}

pub fn run() -> std::io::Result<()> {
    KuuParser::new().run()
}