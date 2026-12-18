use std::fmt;

use super::lexer::KuuLexer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Word(String), // String token representing a word
    Pipe,        // '|' token
    RedirectIn,  // '<' token
    RedirectOut, // '>' token
    RedirectAppend, // '>>' token
    Semicolon,  // ';' token
    Eof,        // End of input
}

impl Token {
    pub fn new() -> Self {
        Self {
            kind: TokenKind::Eof,
        }
    }

    pub fn tokenize(input: &str) -> Vec<Token> {
        let mut lexer = KuuLexer::new(input);
        let mut tokens = Vec::new();

        while let Some(token) = lexer.next_token() {
            let is_eof = token.kind == TokenKind::Eof;
            tokens.push(token);
            if is_eof {
                break;
            }
        }

        tokens
    }
}
 
impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Word(word) => write!(f, "Word({})", word),
            TokenKind::Pipe => write!(f, "Pipe"),
            TokenKind::RedirectIn => write!(f, "RedirectIn"),
            TokenKind::RedirectOut => write!(f, "RedirectOut"),
            TokenKind::RedirectAppend => write!(f, "RedirectAppend"),
            TokenKind::Semicolon => write!(f, "Semicolon"),
            TokenKind::Eof => write!(f, "Eof"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TokenKind, Token};

    #[test]
    fn print_token_kind_formats() {
        println!("{}", TokenKind::Word("hello".into()));
        println!("{}", TokenKind::Pipe);
        println!("{}", TokenKind::RedirectIn);
        println!("{}", TokenKind::RedirectOut);
        println!("{}", TokenKind::RedirectAppend);
        println!("{}", TokenKind::Semicolon);
        println!("{}", TokenKind::Eof);
    }

    #[test]
    fn tokenizes_words_and_punctuation() {
        let tokens = Token::tokenize("echo hello|cat;");

        assert_eq!(
            tokens,
            vec![
                Token { kind: TokenKind::Word("echo".into()) },
                Token { kind: TokenKind::Word("hello".into()) },
                Token { kind: TokenKind::Pipe },
                Token { kind: TokenKind::Word("cat".into()) },
                Token { kind: TokenKind::Semicolon },
                Token { kind: TokenKind::Eof },
            ]
        );
    }

    #[test]
    fn tokenizes_redirect_append() {
        let tokens = Token::tokenize("echo hi>>out");

        assert_eq!(
            tokens,
            vec![
                Token { kind: TokenKind::Word("echo".into()) },
                Token { kind: TokenKind::Word("hi".into()) },
                Token { kind: TokenKind::RedirectAppend },
                Token { kind: TokenKind::Word("out".into()) },
                Token { kind: TokenKind::Eof },
            ]
        );
    }
}

