use std::fmt;

use super::error::KuuError;
use super::lexer::KuuLexer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Word(String),   // String token representing a word
    Pipe,           // '|' token
    RedirectIn,     // '<' token
    RedirectOut,    // '>' token
    RedirectAppend, // '>>' token
    Semicolon,      // ';' token
    Eof,            // End of input
}

impl Token {
    pub fn tokenize(input: &str) -> Result<Vec<Token>, KuuError> {
        let mut lexer = KuuLexer::new(input);
        let mut tokens = Vec::new();

        loop {
            let token = lexer.next_token()?;
            let is_eof = token.kind == TokenKind::Eof;
            tokens.push(token);
            if is_eof {
                break;
            }
        }

        Ok(tokens)
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.kind)
    }
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Word(word) => write!(f, "Word({word:?})"),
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
    use super::{Token, TokenKind};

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
        let tokens = Token::tokenize("echo hello|cat;").unwrap();

        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: TokenKind::Word("echo".into())
                },
                Token {
                    kind: TokenKind::Word("hello".into())
                },
                Token {
                    kind: TokenKind::Pipe
                },
                Token {
                    kind: TokenKind::Word("cat".into())
                },
                Token {
                    kind: TokenKind::Semicolon
                },
                Token {
                    kind: TokenKind::Eof
                },
            ]
        );
    }

    #[test]
    fn tokenizes_redirect_append() {
        let tokens = Token::tokenize("echo hi>>out").unwrap();

        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: TokenKind::Word("echo".into())
                },
                Token {
                    kind: TokenKind::Word("hi".into())
                },
                Token {
                    kind: TokenKind::RedirectAppend
                },
                Token {
                    kind: TokenKind::Word("out".into())
                },
                Token {
                    kind: TokenKind::Eof
                },
            ]
        );
    }

    #[test]
    fn tokenizes_quoted_and_escaped_delimiters_as_words() {
        let tokens = Token::tokenize("echo 'a|b' c\\;d").unwrap();

        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: TokenKind::Word("echo".into())
                },
                Token {
                    kind: TokenKind::Word("a|b".into())
                },
                Token {
                    kind: TokenKind::Word("c;d".into())
                },
                Token {
                    kind: TokenKind::Eof
                },
            ]
        );
    }

    #[test]
    fn reports_unterminated_quotes_and_trailing_escapes() {
        assert_eq!(
            Token::tokenize("echo 'unfinished").unwrap_err().0,
            "unterminated single-quoted string"
        );
        assert_eq!(
            Token::tokenize("echo trailing\\").unwrap_err().0,
            "trailing escape"
        );
    }

    #[test]
    fn formats_tokens_readably() {
        let token = Token {
            kind: TokenKind::Word("echo hello".into()),
        };

        assert_eq!(token.to_string(), "Word(\"echo hello\")");
    }
}
