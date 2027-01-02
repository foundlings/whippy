use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::assigning_clones",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[derive(Clone)]
pub struct Site {
    pub range: TextRange,
    replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let assignment = ast::BinExpr::cast(node.clone())?;
        if !matches!(assignment.op_kind(), Some(ast::BinaryOp::Assignment { op: None })) {
            return None;
        }
        let lhs = assignment.lhs()?;
        let rhs = assignment.rhs()?;
        let (receiver, ufcs, source) = match rhs {
            ast::Expr::MethodCallExpr(call)
                if call.name_ref()?.text() == "to_owned"
                    && call.arg_list()?.args().next().is_none() =>
            {
                (call.receiver()?, false, None)
            },
            ast::Expr::CallExpr(call) => {
                let mut args = call.arg_list()?.args();
                let source = args.next()?;
                if args.next().is_some() {
                    return None;
                }
                let path = ast::PathExpr::cast(call.expr()?.syntax().clone())?;
                if path.path()?.segments().last()?.name_ref()?.text() != "to_owned" {
                    return None;
                }
                (source.clone(), true, Some(source))
            },
            _ => return None,
        };
        let lhs_text = lhs.syntax().text().to_string();
        let source_text = source
            .as_ref()
            .map_or_else(|| receiver.syntax().text().to_string(), |expr| expr.syntax().text().to_string());
        let replacement = if ufcs {
            if matches!(lhs, ast::Expr::PrefixExpr(_)) {
                format!("ToOwned::clone_into({source_text}, {})", lhs_text.trim_start_matches('*'))
            } else {
                format!("ToOwned::clone_into({source_text}, &mut {lhs_text})")
            }
        } else if matches!(lhs, ast::Expr::PrefixExpr(_)) {
            let inner = lhs_text.trim_start_matches('*');
            if lhs_text.starts_with("**") {
                format!("{source_text}.clone_into(&mut (*{inner}))")
            } else {
                format!("{source_text}.clone_into({inner})")
            }
        } else {
            format!("{source_text}.clone_into(&mut {lhs_text})")
        };
        Some(Self { range: assignment.syntax().text_range(), replacement })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::StrCloneInto)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(facts.answer(self.ask().span, Want::StrCloneInto)?, whippy_evidence::Answer::Holds(true)) {
            return None;
        }
        Some((Candidate {
            lint: &LINT,
            range: self.range,
            message: "assigning the result of `ToOwned::to_owned()` may be inefficient",
        }, crate::SourceEdit { range: self.range, replacement: self.replacement.clone() }))
    }
}

#[cfg(test)]
#[path = "tests/str_clone_into.rs"]
mod tests;
