use std::fmt;

use super::error::KuuError;
use super::token::{Token, TokenKind};

#[derive(Debug, Default)]
pub struct KuuParse {
    pub tokens: Vec<Token>,
}

impl KuuParse {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn run(&mut self, input: &str) -> Result<(), KuuError> {
        self.tokens = Token::tokenize(input)?;
        Ok(())
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.first()
    }

    fn peek_kind(&self) -> Option<&TokenKind> {
        self.peek().map(|token| &token.kind)
    }

    fn advance(&mut self) -> Option<Token> {
        if !self.tokens.is_empty() {
            Some(self.tokens.remove(0))
        } else {
            None
        }
    }

    fn eat(&mut self, expected: TokenKind) -> bool {
        if let Some(token) = self.peek() {
            if token.kind == expected {
                self.advance();
                return true;
            }
        }
        false
    }

    fn take_word(&mut self) -> Option<String> {
        let word = match self.peek_kind()? {
            TokenKind::Word(word) => word.clone(),
            _ => return None,
        };
        self.advance();
        Some(word)
    }
}

impl fmt::Display for KuuParse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Tokens:")?;
        for (index, token) in self.tokens.iter().enumerate() {
            write!(f, "\n  {}. {}", index + 1, token)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::KuuParse;

    #[test]
    fn displays_tokens_on_separate_lines() {
        let mut parser = KuuParse::new();
        parser.run("echo hi|cat").unwrap();

        assert_eq!(
            parser.to_string(),
            "Tokens:\n  1. Word(\"echo\")\n  2. Word(\"hi\")\n  3. Pipe\n  4. Word(\"cat\")\n  5. Eof"
        );
    }
}
