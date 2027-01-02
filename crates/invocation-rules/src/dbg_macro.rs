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
    /// The entire argument must be an empty debug call or one more wrapper.
    #[must_use]
    pub fn forwarded(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        use ra_ap_syntax::{AstNode, SyntaxKind, ast};
        let call = ast::MacroCall::cast(node.clone())?;
        call.path()?.as_single_name_ref()?;
        let tree = call.token_tree()?;
        // Inspect a bounded prefix without collecting the entire token tree.
        let mut tokens = tree
            .syntax()
            .descendants_with_tokens()
            .filter_map(|part| part.into_token())
            .filter(|token| !token.kind().is_trivia());
        if tokens.next()?.kind() != SyntaxKind::L_PAREN {
            return None;
        }
        for depth in 0..=1 {
            let first = tokens.next()?;
            if first.kind() != SyntaxKind::IDENT {
                return None;
            }
            let mut next = tokens.next()?;
            let debug = match first.text() {
                "dbg" => true,
                "std" if next.text() == ":" || next.text() == "::" => {
                    if next.text() == ":" && tokens.next()?.text() != ":" {
                        return None;
                    }
                    if tokens.next()?.text() != "dbg" {
                        return None;
                    }
                    next = tokens.next()?;
                    true
                },
                _ => false,
            };
            if next.text() != "!" || tokens.next()?.kind() != SyntaxKind::L_PAREN {
                return None;
            }
            if debug {
                let close = tokens.next()?;
                if close.kind() != SyntaxKind::R_PAREN {
                    return None;
                }
                for _ in 0..=depth {
                    if tokens.next()?.kind() != SyntaxKind::R_PAREN {
                        return None;
                    }
                }
                return tokens.next().is_none().then(|| Self {
                    range: first.text_range().cover(close.text_range()),
                    replacement: "()".to_owned(),
                });
            }
        }
        None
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

#[cfg(test)]
#[path = "tests/dbg_macro.rs"]
mod tests;
