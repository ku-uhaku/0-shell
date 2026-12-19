use super::error::KuuError;
use super::token::{Token, TokenKind};
use std::iter::Peekable;
use std::str::CharIndices;

pub struct KuuLexer<'a> {
    chars: Peekable<CharIndices<'a>>,
}

impl<'a> KuuLexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            chars: src.char_indices().peekable(),
        }
    }

    /* cursor helper methods */

    // Peek at the next character without consuming it
    fn peek(&mut self) -> Option<char> {
        return self.chars.peek().map(|(_, c)| *c);
    }

    // Consume and return the next character
    fn bump(&mut self) -> Option<char> {
        return self.chars.next().map(|(_, c)| c);
    }

    // Consume the next character if it matches the expected character
    fn eat(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.bump();
            return true;
        }
        return false;
    }
    /* cursor helper methods */

    pub fn next_token(&mut self) -> Result<Token, KuuError> {
        self.skip_whitespace_and_comments();
        let kind = match self.peek() {
            None => TokenKind::Eof,
            Some('|') => self.single(TokenKind::Pipe),
            Some('<') => self.single(TokenKind::RedirectIn),
            Some('>') => self.one_or_two(TokenKind::RedirectOut, TokenKind::RedirectAppend),
            Some(';') => self.single(TokenKind::Semicolon),
            Some(_) => TokenKind::Word(self.read_word()?),
        };
        Ok(Token { kind })
    }

    pub fn ends_word(c: char) -> bool {
        c.is_whitespace() || matches!(c, '|' | '<' | '>' | ';')
    }

    fn read_word(&mut self) -> Result<String, KuuError> {
        let mut word: String = String::new();

        while let Some(c) = self.peek() {
            if Self::ends_word(c) {
                break;
            }
            self.bump(); // Consume the character

            match c {
                '\\' => self.read_escaped_char(&mut word)?,
                '\'' => self.read_single_quoted_string(&mut word)?,
                '"' => self.read_double_quoted_string(&mut word)?,
                _ => word.push(c),
            }
        }
        Ok(word)
    }

    fn read_escaped_char(&mut self, word: &mut String) -> Result<(), KuuError> {
        if let Some(c) = self.bump() {
            word.push(c);
            return Ok(());
        }
        Err(KuuError("trailing escape"))
    }

    fn read_single_quoted_string(&mut self, word: &mut String) -> Result<(), KuuError> {
        while let Some(c) = self.bump() {
            if c == '\'' {
                return Ok(());
            }
            word.push(c);
        }
        Err(KuuError("unterminated single-quoted string"))
    }

    fn read_double_quoted_string(&mut self, word: &mut String) -> Result<(), KuuError> {
        while let Some(c) = self.bump() {
            if c == '"' {
                return Ok(());
            }
            if c == '\\' {
                self.read_escaped_char(word)?;
            } else {
                word.push(c);
            }
        }
        Err(KuuError("unterminated double-quoted string"))
    }

    fn single(&mut self, kind: TokenKind) -> TokenKind {
        self.bump(); // Consume the character
        kind
    }

    fn one_or_two(&mut self, single_kind: TokenKind, double_kind: TokenKind) -> TokenKind {
        self.bump();
        if self.eat('>') {
            return double_kind;
        }
        single_kind
    }

    fn skip_whitespace_and_comments(&mut self) {
        while let Some(c) = self.peek() {
            match c {
                ' ' | '\t' | '\n' | '\r' => {
                    self.bump();
                }
                '#' => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                _ => break, // Stop skipping when a non-whitespace/comment character is found
            }
        }
    }
}
