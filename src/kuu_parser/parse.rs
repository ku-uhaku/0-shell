use super::lexer::LexError;
use super::token::{Token, TokenKind};

#[derive(Debug, Default)]
pub struct KuuParse {
    pub tokens: Vec<Token>,
}

impl KuuParse {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn run(&mut self, input: &str) -> Result<&[Token], LexError> {
        self.tokens = Token::tokenize(input)?;
        Ok(&self.tokens)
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
