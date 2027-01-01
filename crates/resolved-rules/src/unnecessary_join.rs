use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_join",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    collect: TextRange,
    layers: usize,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let join = ast::MethodCallExpr::cast(node.clone())?;
        if !join.name_ref().is_some_and(|name| name.text() == "join") {
            return None;
        }
        let mut arguments = join.arg_list()?.args();
        let separator = arguments.next()?;
        if arguments.next().is_some() || !empty_string(separator) {
            return None;
        }
        let mut receiver = join.receiver()?;
        let mut layers = 0;
        while let ast::Expr::ParenExpr(paren) = receiver {
            paren.r_paren_token()?;
            receiver = paren.expr()?;
            layers += 1;
        }
        let ast::Expr::MethodCallExpr(collect) = receiver else {
            return None;
        };
        if !collect
            .name_ref()
            .is_some_and(|name| name.text() == "collect")
            || collect.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let name = collect.name_ref()?;
        let range = TextRange::new(
            name.syntax().text_range().start(),
            join.syntax().text_range().end(),
        );
        Some(Self {
            range,
            layers,
            collect: collect.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.collect, Want::JoinedStrings)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let ask = self.ask();
        if !matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true))) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "called `.collect::<Vec<String>>().join(\"\")` on an iterator",
            },
            crate::SourceEdit {
                range: self.range,
                // The primary span consumes the closing delimiters but leaves the opening ones.
                replacement: format!("collect::<String>(){}", ")".repeat(self.layers)),
            },
        ))
    }
}

fn empty_string(expression: ast::Expr) -> bool {
    matches!(
        expression,
        ast::Expr::Literal(literal)
            if matches!(literal.kind(), ast::LiteralKind::String(value)
                if value.value().is_ok_and(|value| value.is_empty()))
    )
}

#[cfg(test)]
#[path = "tests/unnecessary_join.rs"]
mod tests;
