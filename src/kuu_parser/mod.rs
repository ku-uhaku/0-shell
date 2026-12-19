pub mod ast;
mod display;
mod error;
pub mod lexer;
pub mod parse;
mod read;
pub mod token;

use parse::KuuParse;
use read::KuuInput;

#[derive(Debug, Default)]
pub struct KuuParser;

impl KuuParser {
    pub fn new() -> Self {
        Self
    }

    pub fn run(&self) -> std::io::Result<()> {
        let input = KuuInput::new();
        let mut parser = KuuParse::new();

        input.run(|line| match parser.run(line) {
            Ok(()) => println!("{parser}"),
            Err(error) => eprintln!("Lexer error: {error}"),
        })
    }
}

pub fn run() -> std::io::Result<()> {
    KuuParser::new().run()
}
