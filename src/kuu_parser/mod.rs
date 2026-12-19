pub mod ast;
mod display;
mod error;
pub mod lexer;
pub mod parse;
mod read;
pub mod token;

use crate::kuu_built;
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
            Ok(()) => {
                let is_echo = parser
                    .ast
                    .first()
                    .and_then(|pipeline| pipeline.first())
                    .is_some_and(|command| command.args.first().is_some_and(|name| name == "echo"));

                if is_echo {
                    if let Some(command) = parser.ast.first().and_then(|pipeline| pipeline.first())
                    {
                        kuu_built::echo(&command.args[1..]);
                    }
                } else {
                    println!("{parser}");
                }
            }
            Err(error) => eprintln!("Lexer error: {error}"),
        })
    }
}

pub fn run() -> std::io::Result<()> {
    KuuParser::new().run()
}
