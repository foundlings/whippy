use crate::option_transform::{Proof, Site as TransformSite};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cmp_owned",
    groups: &["clippy::default", "clippy::perf"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Vec<TransformSite> {
    let Some(binary) = ast::BinExpr::cast(node.clone()) else {
        return Vec::new();
    };
    if !matches!(binary.op_kind(), Some(ast::BinaryOp::CmpOp(_))) {
        return Vec::new();
    }
    let Some(left) = binary.lhs() else {
        return Vec::new();
    };
    let Some(right) = binary.rhs() else {
        return Vec::new();
    };
    [(&left, &right), (&right, &left)]
        .into_iter()
        .filter_map(|(owned, other)| {
            let ast::Expr::MethodCallExpr(call) = owned else {
                return None;
            };
            let item = match call.name_ref()?.text() {
                "to_owned" => StandardItem::ToOwned,
                "to_string" => StandardItem::ToString,
                _ => return None,
            };
            if call.arg_list()?.args().next().is_some() {
                return None;
            }
            Some(TransformSite::new(
                call.syntax(),
                &LINT,
                "this creates an owned instance just for comparison",
                [
                    Proof::standard(call, item),
                    Proof::owned_comparison(call, other),
                ],
            ))
        })
        .collect()
}

pub struct Site {
    pub range: TextRange,
    argument_range: TextRange,
    argument: String,
    other_span: Span,
    message: &'static str,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        let Some(binary) = ast::BinExpr::cast(node.clone()) else {
            return Vec::new();
        };
        if !matches!(binary.op_kind(), Some(ast::BinaryOp::CmpOp(_))) {
            return Vec::new();
        }
        let (Some(left), Some(right)) = (binary.lhs(), binary.rhs()) else {
            return Vec::new();
        };
        [(&left, &right), (&right, &left)]
            .into_iter()
            .filter_map(|(owned, other)| {
                let expression = match owned {
                    ast::Expr::CallExpr(call) => {
                        let arguments = call.arg_list()?;
                        let mut values = arguments.args();
                        let argument = values.next()?;
                        if values.next().is_some() {
                            return None;
                        }
                        let ast::Expr::PathExpr(path) = call.expr()? else {
                            return None;
                        };
                        if path.path()?.segment()?.name_ref()?.text() != "from" {
                            return None;
                        }
                        (call.syntax(), argument)
                    }
                    ast::Expr::MethodCallExpr(call)
                        if call.name_ref()?.text() == "to_owned"
                            && call.arg_list()?.args().next().is_none() =>
                    {
                        (call.syntax(), call.receiver()?)
                    }
                    _ => return None,
                };
                Some(Self {
                    range: expression.0.text_range(),
                    argument_range: expression.1.syntax().text_range(),
                    argument: expression.1.syntax().text().to_string(),
                    other_span: crate::span(other.syntax().text_range()),
                    message: "this creates an owned instance just for comparison",
                })
            })
            .collect()
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::BorrowedComparison(self.other_span))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let Answer::BorrowedComparison(Some(edit)) = facts.answer(
            self.question().span,
            Want::BorrowedComparison(self.other_span),
        )? else {
            return None;
        };
        let replacement = match edit {
            whippy_evidence::ComparisonEdit::Direct => self.argument.clone(),
            whippy_evidence::ComparisonEdit::Dereference => format!("*{}", self.argument),
        };
        Some((
            Candidate {
                range: self.range,
                lint: &LINT,
                message: self.message,
            },
            crate::SourceEdit {
                range: self.argument_range,
                replacement,
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/cmp_owned.rs"]
mod tests;
