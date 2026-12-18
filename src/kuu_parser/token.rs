pub struct Token;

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
        Self
    }

    pub fn tokenize(input: &str) -> Vec<Token> {
        return vec![]; // Placeholder implementation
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

