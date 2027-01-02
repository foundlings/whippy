use crate::{Invocation, Target, standard};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::Origin;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::dbg_macro",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub const NAMES: [&str; 1] = ["dbg"];

#[must_use]
pub fn check(
    invocation: &Invocation,
    origin: Origin,
    path: &str,
    settings: &Settings,
    target: Target,
) -> Option<Candidate> {
    if (target == Target::Test && settings.allow_dbg_in_tests) || !standard(origin, path, &NAMES) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: invocation.range,
        message: "the `dbg!` macro is intended as a debugging tool",
    })
}

/// A direct formatting argument whose source range belongs to the caller.
pub struct Printed {
    pub range: ra_ap_syntax::TextRange,
    pub replacement: String,
}

impl Printed {
    /// Find an empty standard dbg invocation forwarded through macro syntax.
    #[must_use]
    pub fn forwarded(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        use ra_ap_syntax::{AstNode, SyntaxKind, ast};

        let call = ast::MacroCall::cast(node.clone())?;
        let path = call.path()?;
        if path.qualifier().is_some() || path.syntax().text().to_string().contains("::") {
            return None;
        }
        let tree = call.token_tree()?;
        let tokens: Vec<_> = tree
            .syntax()
            .descendants_with_tokens()
            .filter_map(|part| part.into_token())
            .filter(|token| !token.kind().is_trivia())
            .collect();
        if tokens.first()?.kind() != SyntaxKind::L_PAREN
            || tokens.last()?.kind() != SyntaxKind::R_PAREN
        {
            return None;
        }
        let (range, end) = forwarded_dbg(&tokens, 1, 0)?;
        if end + 1 != tokens.len() - 1 {
            return None;
        }
        Some(Self {
            range,
            replacement: "()".to_owned(),
        })
    }

    #[must_use]
    pub fn lower(
        expr: &ra_ap_syntax::ast::Expr,
        source: &dyn Fn(ra_ap_syntax::TextRange) -> Option<ra_ap_syntax::TextRange>,
    ) -> Option<Self> {
        use ra_ap_syntax::{AstNode, SyntaxKind, ast};
        let ast::Expr::MacroExpr(expr) = expr else {
            return None;
        };
        let call = expr.macro_call()?;
        if !matches!(
            call.path()?.syntax().text().to_string().as_str(),
            "dbg" | "std::dbg"
        ) {
            return None;
        }
        let tree = call.token_tree()?;
        let mut parts = tree
            .syntax()
            .children_with_tokens()
            .filter(|part| !part.kind().is_trivia());
        if parts.next()?.kind() != SyntaxKind::L_PAREN {
            return None;
        }
        let value = parts.next()?.into_token()?;
        if value.kind() != SyntaxKind::IDENT
            || parts.next()?.kind() != SyntaxKind::R_PAREN
            || parts.next().is_some()
        {
            return None;
        }
        Some(Self {
            range: source(call.syntax().text_range())?,
            replacement: value.text().to_owned(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        whippy_evidence::Ask {
            span: crate::span(self.range),
            want: whippy_evidence::Want::PrintDbg,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &whippy_evidence::Facts) -> Option<Candidate> {
        let ask = self.ask();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "the `dbg!` macro is intended as a debugging tool",
        })
    }
}

fn forwarded_dbg(
    tokens: &[ra_ap_syntax::SyntaxToken],
    start: usize,
    wrappers: u8,
) -> Option<(ra_ap_syntax::TextRange, usize)> {
    use ra_ap_syntax::SyntaxKind;

    let first = tokens.get(start)?;
    if first.kind() != SyntaxKind::IDENT {
        return None;
    }
    let terminal = if first.text() == "dbg"
        && tokens
            .get(start + 1)
            .is_some_and(|token| token.kind() == SyntaxKind::BANG)
    {
        true
    } else if first.text() == "std"
        && tokens
            .get(start + 1)
            .is_some_and(|token| token.kind() == SyntaxKind::COLON2)
        && tokens.get(start + 2).is_some_and(|token| token.text() == "dbg")
        && tokens
            .get(start + 3)
            .is_some_and(|token| token.kind() == SyntaxKind::BANG)
    {
        true
    } else {
        if wrappers >= 1
            || tokens
                .get(start + 1)
                .is_none_or(|token| token.kind() != SyntaxKind::BANG)
        {
            return None;
        }
        let open = tokens.get(start + 2)?;
        if open.kind() != SyntaxKind::L_PAREN {
            return None;
        }
        let (range, end) = forwarded_dbg(tokens, start + 3, wrappers + 1)?;
        let close_index = end + 1;
        if tokens.get(close_index)?.kind() != SyntaxKind::R_PAREN {
            return None;
        }
        return Some((range, close_index));
    };
    let bang = if first.text() == "std" { start + 3 } else { start + 1 };
    if !terminal || tokens.get(bang + 1)?.kind() != SyntaxKind::L_PAREN {
        return None;
    }
    let close_index = bang + 2;
    let close = tokens.get(close_index)?;
    if close.kind() != SyntaxKind::R_PAREN {
        return None;
    }
    Some((
        ra_ap_syntax::TextRange::new(first.text_range().start(), close.text_range().end()),
        close_index,
    ))
}

#[cfg(test)]
#[path = "tests/dbg_macro.rs"]
mod tests;
