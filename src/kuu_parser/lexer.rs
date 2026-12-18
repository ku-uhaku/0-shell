use super::token::{Token, TokenKind};
use std::iter::Peekable;
use std::str::CharIndices;

pub struct KuuLexer<'a> {
    src: &'a str,
    chars: Peekable<CharIndices<'a>>,
}

impl<'a> KuuLexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            src,
            chars: src.char_indices().peekable(),
        }
    }

    /* cursor helper methods */

    // Peek at the next character without consuming it
    fn peek(&mut self) -> Option<char> {
        return self.chars.peek().map(|(_, c)| *c);
    }

    // Get the current offset in the source string
    fn offset(&mut self) -> usize {
        return self.chars.peek().map(|&(i, _)| i).unwrap_or(self.src.len());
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

    pub fn next_token(&mut self) -> Option<Token> {
        self.skip_whitespace_and_comments();
        let kind = match self.peek() {
            None => TokenKind::Eof,
            Some('|') => self.single(TokenKind::Pipe),
            Some('<') => self.single(TokenKind::RedirectIn),
            Some('>') => self.one_or_two(TokenKind::RedirectOut, TokenKind::RedirectAppend),
            Some(';') => self.single(TokenKind::Semicolon),
            Some(c) => TokenKind::Word(self.read_word(c)?),
        };
        Some(Token { kind })
    }

    fn read_word(&mut self, first: char) -> Option<String> {
        // TO DO
        None
    }

    fn single(&mut self, kind: TokenKind) -> TokenKind {
        self.bump(); // Consume the character
        return kind;
    }

    fn one_or_two(&mut self, single_kind: TokenKind, double_kind: TokenKind) -> TokenKind {
        self.bump(); // Consume the first character
        if self.eat('>') {
            return double_kind; // If the next character is also '>', return double_kind
        }
        return single_kind; // Otherwise, return single_kind
    }

    fn skip_whitespace_and_comments(&mut self) {
        while let Some(c) = self.peek() {
            match c {
                ' ' | '\t' | '\n' => {
                    self.bump();
                }
                '#' => {
                    // Skip comments until the end of the line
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
