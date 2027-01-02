use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use crate::assigning_clones::LINT;

#[derive(Clone)]
pub struct Site {
    pub range: TextRange,
    replacement: String,
    msrv: crate::written_msrv::Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let assignment = ast::BinExpr::cast(node.clone())?;
        if !matches!(
            assignment.op_kind(),
            Some(ast::BinaryOp::Assignment { op: None })
        ) {
            return None;
        }
        let lhs = assignment.lhs()?;
        let rhs = assignment.rhs()?;
        let (receiver, ufcs) = match rhs {
            ast::Expr::MethodCallExpr(call)
                if call.name_ref()?.text() == "to_owned"
                    && call.arg_list()?.args().next().is_none() =>
            {
                (call.receiver()?, false)
            },
            ast::Expr::CallExpr(call) => {
                if call.expr()?.syntax().text().to_string() != "ToOwned::to_owned" {
                    return None;
                }
                let mut args = call.arg_list()?.args();
                let source = args.next()?;
                if args.next().is_some() {
                    return None;
                }
                let path = ast::PathExpr::cast(call.expr()?.syntax().clone())?;
                if path.path()?.segments().last()?.name_ref()?.text() != "to_owned" {
                    return None;
                }
                (source, true)
            },
            _ => return None,
        };
        let ast::Expr::PathExpr(src) = receiver else {
            return None;
        };
        let source_text = src.syntax().text().to_string();
        let destination = match lhs {
            ast::Expr::PathExpr(path) => format!("&mut {}", path.syntax()),
            ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
                match prefix.expr()? {
                    ast::Expr::PathExpr(path) => path.syntax().text().to_string(),
                    ast::Expr::PrefixExpr(inner)
                        if inner.op_kind() == Some(ast::UnaryOp::Deref)
                            && matches!(inner.expr()?, ast::Expr::PathExpr(_)) =>
                    {
                        format!("&mut ({})", inner.syntax())
                    },
                    _ => return None,
                }
            },
            _ => return None,
        };
        let replacement = if ufcs {
            format!("ToOwned::clone_into({source_text}, {destination})")
        } else {
            format!("{source_text}.clone_into({destination})")
        };
        Some(Self {
            range: assignment.syntax().text_range(),
            replacement,
            msrv: crate::written_msrv::inherited(node)?,
        })
    }

    #[must_use]
    pub fn supports_msrv(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        match self.msrv {
            crate::written_msrv::Msrv::Explicit(major, minor) => (major, minor) >= (1, 63),
            crate::written_msrv::Msrv::Unspecified => match configured {
                Some(text) => crate::written_msrv::parse(text).is_some_and(|v| v >= (1, 63)),
                None => manifest.is_none_or(|v| v >= (1, 63)),
            },
        }
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::StrCloneInto)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(
            facts.answer(self.ask().span, Want::StrCloneInto)?,
            whippy_evidence::Answer::Holds(true)
        ) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "assigning the result of `ToOwned::to_owned()` may be inefficient",
            },
            crate::SourceEdit {
                range: self.range,
                replacement: self.replacement.clone(),
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/str_clone_into.rs"]
mod tests;
