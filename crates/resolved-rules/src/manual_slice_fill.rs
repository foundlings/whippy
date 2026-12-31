use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasArgList, HasLoopBody, HasName, RangeItem},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_slice_fill",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    question: TextRange,
    replacement: String,
    has_comments: bool,
}

impl Site {
    #[must_use]
    pub fn lower(loop_: &ast::ForExpr) -> Option<Self> {
        let ast::Pat::IdentPat(binding) = loop_.pat()? else {
            return None;
        };
        let binding = binding.name()?.text().to_string();
        let body = loop_.loop_body()?;
        let statements = body.stmt_list()?.statements().collect::<Vec<_>>();
        let [ast::Stmt::ExprStmt(statement)] = statements.as_slice() else {
            return None;
        };
        let ast::Expr::BinExpr(assignment) = statement.expr()? else {
            return None;
        };
        if assignment.op_kind() != Some(ast::BinaryOp::Assignment { op: None }) {
            return None;
        }
        let value = assignment.rhs()?;
        if !matches!(value, ast::Expr::Literal(_) | ast::Expr::PathExpr(_)) {
            return None;
        }
        let lhs = assignment.lhs()?;
        let iterable = loop_.iterable()?;
        let (matches_shape, receiver) = match (&lhs, &iterable) {
            (ast::Expr::IndexExpr(index), ast::Expr::RangeExpr(range)) => {
                let (Some(start), Some(end), Some(base), Some(subscript)) =
                    (range.start(), range.end(), index.base(), index.index())
                else {
                    return None;
                };
                (
                    range.op_kind()? == ast::RangeOp::Exclusive
                        && start.syntax().text().to_string() == "0"
                        && written_local(&subscript).as_deref() == Some(binding.as_str())
                        && written_local(&base) == written_range_receiver(&end),
                    base.syntax().text().to_string(),
                )
            },
            (ast::Expr::PrefixExpr(dereference), _) => {
                let target = dereference.expr()?;
                let matches = dereference
                    .op_token()
                    .is_some_and(|token| token.text() == "*")
                    && written_local(&target).as_deref() == Some(binding.as_str())
                    && matches!(iterable, ast::Expr::PathExpr(_) | ast::Expr::RefExpr(_));
                let receiver = match &iterable {
                    ast::Expr::RefExpr(reference) => reference.expr()?,
                    ast::Expr::PathExpr(path) => ast::Expr::PathExpr(path.clone()),
                    _ => return None,
                };
                (matches, receiver.syntax().text().to_string())
            },
            _ => (false, String::new()),
        };
        matches_shape.then_some(Self {
            range: code_range(loop_.syntax()),
            question: loop_.syntax().text_range(),
            replacement: format!("{receiver}.fill({});", value.syntax().text()),
            has_comments: body.syntax().descendants_with_tokens().any(|element| {
                element
                    .into_token()
                    .is_some_and(|token| token.kind() == ra_ap_syntax::SyntaxKind::COMMENT)
            }),
        })
    }

    #[must_use]
    pub fn replacement(&self) -> (&str, bool) {
        (&self.replacement, self.has_comments)
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.question, Want::ManualSliceFill)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.ask().span, Want::ManualSliceFill)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "manually filling a slice",
            })
    }
}

fn written_local(expression: &ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = expression else {
        return None;
    };
    Some(path.path()?.as_single_name_ref()?.text().to_string())
}

fn written_range_receiver(expression: &ast::Expr) -> Option<String> {
    let ast::Expr::MethodCallExpr(call) = expression else {
        return None;
    };
    if call.name_ref()?.text() != "len" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    written_local(&call.receiver()?)
}

#[cfg(test)]
#[path = "tests/manual_slice_fill.rs"]
mod tests;
