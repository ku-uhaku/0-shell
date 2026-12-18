use std::io::{self, Write};

#[derive(Debug, Default)]
pub struct KuuInput;

impl KuuInput {
    pub fn new() -> Self {
        Self
    }

    pub fn run<F>(&self, mut callback: F) -> io::Result<()>
    where
        F: FnMut(&str),
    {
        loop {
            print!("> ");
            io::stdout().flush()?;

            let mut line = String::new();

            match io::stdin().read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    let line = line.trim();

                    if !line.is_empty() {
                        callback(line);
                    }
                }
                Err(err) => {
                    eprintln!("Error reading input: {}", err);
                    break;
                }
            }
        }

        Ok(())
    }
}