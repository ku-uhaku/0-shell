use std::fmt;

use super::ast::RedirectKind;
use super::parse::KuuParse;

impl fmt::Display for KuuParse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.format_ast(f)?;
        self.format_tokens(f)
    }
}

impl KuuParse {
    fn format_ast(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "AST:")?;
        if self.ast.is_empty() {
            writeln!(f, "  (empty)")?;
        }

        for (pipeline_index, pipeline) in self.ast.iter().enumerate() {
            writeln!(f, "  Pipeline {}:", pipeline_index + 1)?;
            for (command_index, command) in pipeline.iter().enumerate() {
                writeln!(f, "    Command {}:", command_index + 1)?;
                writeln!(f, "      args: {:?}", command.args)?;
                self.format_redirect_in(f, command.redirect_in.as_deref())?;
                self.format_redirect_out(f, command.redirect_out.as_ref())?;
            }
        }
        Ok(())
    }

    fn format_redirect_in(&self, f: &mut fmt::Formatter<'_>, target: Option<&str>) -> fmt::Result {
        match target {
            Some(target) => writeln!(f, "      stdin: {target:?}"),
            None => writeln!(f, "      stdin: (none)"),
        }
    }

    fn format_redirect_out(
        &self,
        f: &mut fmt::Formatter<'_>,
        redirect: Option<&super::ast::Redirection>,
    ) -> fmt::Result {
        match redirect {
            Some(redirect) => {
                let operator = match redirect.kind {
                    RedirectKind::Out => ">",
                    RedirectKind::Append => ">>",
                };
                writeln!(f, "      stdout: {operator} {:?}", redirect.target)
            }
            None => writeln!(f, "      stdout: (none)"),
        }
    }

    fn format_tokens(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Tokens:")?;
        if self.tokens.is_empty() {
            writeln!(f, "  (none)")?;
        }
        for (index, token) in self.tokens.iter().enumerate() {
            writeln!(f, "  {}. {}", index + 1, token)?;
        }
        Ok(())
    }
}
