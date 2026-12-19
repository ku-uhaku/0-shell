pub use super::ast::{Command, Pipeline, Program, RedirectKind, Redirection};
use super::error::KuuError;
use super::token::{Token, TokenKind};

#[derive(Debug, Default)]
pub struct KuuParse {
    pub tokens: Vec<Token>,
    pub ast: Program,
}

impl KuuParse {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn run(&mut self, input: &str) -> Result<(), KuuError> {
        self.tokens = Token::tokenize(input)?;
        self.ast.clear();
        self.ast = self.parse_program()?;
        Ok(())
    }

    fn parse_program(&self) -> Result<Program, KuuError> {
        let mut program = Program::new();
        let mut index = 0;

        if self.peek_kind_at(index) == Some(&TokenKind::Eof) {
            return Ok(program);
        }

        loop {
            match self.peek_kind_at(index) {
                Some(TokenKind::Semicolon) => return Err(KuuError("unexpected semicolon")),
                Some(TokenKind::Pipe) => return Err(KuuError("missing command before pipe")),
                _ => {}
            }

            let pipeline = self.parse_pipeline(&mut index)?;
            program.push(pipeline);

            match self.peek_kind_at(index) {
                Some(TokenKind::Semicolon) => {
                    index += 1;
                    if self.peek_kind_at(index) == Some(&TokenKind::Eof) {
                        break;
                    }
                    if self.peek_kind_at(index) == Some(&TokenKind::Semicolon) {
                        return Err(KuuError("unexpected semicolon"));
                    }
                }
                Some(TokenKind::Eof) | None => break,
                _ => return Err(KuuError("unexpected token")),
            }
        }

        Ok(program)
    }

    fn parse_pipeline(&self, index: &mut usize) -> Result<Pipeline, KuuError> {
        let mut pipeline = Pipeline::new();

        loop {
            pipeline.push(self.parse_command(index)?);

            match self.peek_kind_at(*index) {
                Some(TokenKind::Pipe) => {
                    *index += 1;
                    if self.is_pipeline_end(*index) {
                        return Err(KuuError("missing command after pipe"));
                    }
                }
                _ => break,
            }
        }

        Ok(pipeline)
    }

    fn parse_command(&self, index: &mut usize) -> Result<Command, KuuError> {
        let mut command = Command::default();

        loop {
            match self.peek_kind_at(*index) {
                Some(TokenKind::Word(word)) => {
                    command.args.push(word.clone());
                    *index += 1;
                }
                Some(TokenKind::RedirectIn) => {
                    command.redirect_in = Some(self.take_redirect_target(index)?);
                }
                Some(TokenKind::RedirectOut) => {
                    command.redirect_out = Some(self.take_redirection(index, RedirectKind::Out)?);
                }
                Some(TokenKind::RedirectAppend) => {
                    command.redirect_out =
                        Some(self.take_redirection(index, RedirectKind::Append)?);
                }
                _ => break,
            }
        }

        if command.args.is_empty() {
            return Err(KuuError("command has no arguments"));
        }

        Ok(command)
    }

    fn is_pipeline_end(&self, index: usize) -> bool {
        matches!(
            self.peek_kind_at(index),
            Some(TokenKind::Pipe) | Some(TokenKind::Semicolon) | Some(TokenKind::Eof) | None
        )
    }

    fn peek_kind_at(&self, index: usize) -> Option<&TokenKind> {
        self.tokens.get(index).map(|token| &token.kind)
    }

    fn take_redirect_target(&self, index: &mut usize) -> Result<String, KuuError> {
        *index += 1;
        self.take_word_at(index)
            .ok_or(KuuError("missing redirection target"))
    }

    fn take_redirection(
        &self,
        index: &mut usize,
        kind: RedirectKind,
    ) -> Result<Redirection, KuuError> {
        let target = self.take_redirect_target(index)?;
        Ok(Redirection { kind, target })
    }

    fn take_word_at(&self, index: &mut usize) -> Option<String> {
        let word = match self.tokens.get(*index)? {
            Token {
                kind: TokenKind::Word(word),
            } => word.clone(),
            _ => return None,
        };
        *index += 1;
        Some(word)
    }
}

#[cfg(test)]
mod tests {
    use super::{KuuParse, RedirectKind};

    #[test]
    fn displays_ast_and_tokens() {
        let mut parser = KuuParse::new();
        parser.run("echo hi|cat").unwrap();

        assert_eq!(
            parser.to_string(),
            "AST:\n  Pipeline 1:\n    Command 1:\n      args: [\"echo\", \"hi\"]\n      stdin: (none)\n      stdout: (none)\n    Command 2:\n      args: [\"cat\"]\n      stdin: (none)\n      stdout: (none)\nTokens:\n  1. Word(\"echo\")\n  2. Word(\"hi\")\n  3. Pipe\n  4. Word(\"cat\")\n  5. Eof\n"
        );
    }

    #[test]
    fn displays_redirection_details_and_empty_ast() {
        let mut parser = KuuParse::new();
        parser.run("cat <input >>output").unwrap();

        let display = parser.to_string();
        assert!(display.contains("stdin: \"input\""));
        assert!(display.contains("stdout: >> \"output\""));

        parser.run("").unwrap();
        assert!(
            parser
                .to_string()
                .contains("AST:\n  (empty)\nTokens:\n  1. Eof")
        );
    }

    #[test]
    fn parses_commands_pipelines_and_sequences() {
        let mut parser = KuuParse::new();
        parser.run("echo hi | cat; ls >>log").unwrap();

        assert_eq!(parser.ast.len(), 2);
        assert_eq!(parser.ast[0][0].args, vec!["echo", "hi"]);
        assert_eq!(parser.ast[0][1].args, vec!["cat"]);
        assert_eq!(parser.ast[1][0].args, vec!["ls"]);
        assert_eq!(
            parser.ast[1][0]
                .redirect_out
                .as_ref()
                .map(|redirect| redirect.kind),
            Some(RedirectKind::Append)
        );
        assert_eq!(
            parser.ast[1][0]
                .redirect_out
                .as_ref()
                .map(|redirect| redirect.target.as_str()),
            Some("log")
        );
    }

    #[test]
    fn rejects_incomplete_pipeline_and_redirection() {
        let mut parser = KuuParse::new();

        assert_eq!(
            parser.run("echo hi |").unwrap_err().0,
            "missing command after pipe"
        );
        assert_eq!(
            parser.run("echo hi >>").unwrap_err().0,
            "missing redirection target"
        );
    }
}
