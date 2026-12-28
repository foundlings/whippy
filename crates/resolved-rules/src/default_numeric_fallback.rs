use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::default_numeric_fallback",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub enum ClosurePolicy {
    Independent,
    Clippy,
}

#[derive(Clone, Copy)]
enum Origin {
    Closure,
    Other,
}

#[derive(Clone, Copy)]
pub struct NumericFallback {
    origin: Origin,
    pub range: TextRange,
    expression: TextRange,
}

impl NumericFallback {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let mut origin = Origin::Other;
        let expr = if let Some(statement) = ast::LetStmt::cast(node.clone()) {
            if statement.ty().is_some() {
                return None;
            }
            let value = statement.initializer()?;
            if let ast::Expr::ClosureExpr(closure) = value {
                let output = closure.body()?;
                if closure.async_token().is_none() && !matches!(output, ast::Expr::MatchExpr(_)) {
                    origin = Origin::Closure;
                }
                output
            } else {
                value
            }
        } else if let Some(record) = ast::RecordExpr::cast(node.clone()) {
            let parent = node.parent()?;
            if !ast::ExprStmt::can_cast(parent.kind()) && !ast::LetStmt::can_cast(parent.kind()) {
                return None;
            }
            let list = record.record_expr_field_list()?;
            let mut fields = list.fields();
            let first = fields.next()?;
            if list.dotdot_token().is_some() || fields.next().is_some() {
                return None;
            }
            first.expr()?
        } else {
            let list = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
                if call.generic_arg_list().is_some() {
                    return None;
                }
                call.arg_list()?
            } else {
                let call = ast::CallExpr::cast(node.clone())?;
                let ast::Expr::PathExpr(_) = call.expr()? else {
                    return None;
                };
                call.arg_list()?
            };
            let mut arguments = list.args();
            let first = arguments.next()?;
            if arguments.next().is_some() {
                return None;
            }
            first
        };
        if let ast::Expr::MacroExpr(invocation) = &expr {
            use ra_ap_syntax::SyntaxKind;
            let call = invocation.macro_call()?;
            if !ast::LetStmt::can_cast(node.kind())
                || call.path()?.segment()?.name_ref()?.text() != "vec"
            {
                return None;
            }
            let tree = call.token_tree()?;
            let mut tokens = tree
                .syntax()
                .children_with_tokens()
                .filter(|part| !part.kind().is_trivia());
            tokens.next()?;
            if !matches!(
                tokens.next()?.kind(),
                SyntaxKind::INT_NUMBER | SyntaxKind::FLOAT_NUMBER
            ) {
                return None;
            }
            return Some(Self {
                origin: Origin::Other,
                range: code_range(node),
                expression: node.text_range(),
            });
        }
        if !matches!(
            expr,
            ast::Expr::Literal(_)
                | ast::Expr::PrefixExpr(_)
                | ast::Expr::ParenExpr(_)
                | ast::Expr::TupleExpr(_)
                | ast::Expr::ArrayExpr(_)
                | ast::Expr::IfExpr(_)
                | ast::Expr::MatchExpr(_)
                | ast::Expr::BlockExpr(_)
        ) || !expr
            .syntax()
            .descendants()
            .filter_map(ast::Literal::cast)
            .any(|literal| match literal.kind() {
                ast::LiteralKind::IntNumber(number) => number.suffix().is_none(),
                ast::LiteralKind::FloatNumber(number) => number.suffix().is_none(),
                ast::LiteralKind::String(_)
                | ast::LiteralKind::ByteString(_)
                | ast::LiteralKind::CString(_)
                | ast::LiteralKind::Char(_)
                | ast::LiteralKind::Byte(_)
                | ast::LiteralKind::Bool(_) => false,
            })
        {
            return None;
        }
        Some(Self {
            origin,
            range: code_range(node),
            expression: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(&self, policy: ClosurePolicy) -> Ask {
        let want = match (self.origin, policy) {
            (Origin::Closure, ClosurePolicy::Clippy) => Want::ClippyClosureOutputs,
            (Origin::Closure, ClosurePolicy::Independent) | (Origin::Other, _) => {
                Want::NumericFallback
            },
        };
        ask(self.expression, want)
    }

    pub fn check<'a>(
        &self,
        facts: &'a Facts,
        policy: ClosurePolicy,
    ) -> impl Iterator<Item = Candidate> + 'a {
        let question = self.question(policy);
        let spans = if let Some(Answer::Spans(found)) = facts.answer(question.span, question.want) {
            found.as_slice()
        } else {
            &[]
        };
        spans.iter().map(|span| Candidate {
            lint: &LINT,
            range: TextRange::new(span.start.into(), span.end.into()),
            message: "default numeric fallback might occur",
        })
    }
}

#[cfg(test)]
#[path = "tests/default_numeric_fallback.rs"]
mod tests;
