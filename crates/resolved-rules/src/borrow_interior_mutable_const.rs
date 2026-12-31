use crate::ask;
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasGenericParams, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::borrow_interior_mutable_const",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    name: String,
    expression: TextRange,
    qualified: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only a written borrow or projection can identify a constant place"
        )]
        let (expression, range) = match ast::Expr::cast(node.clone())? {
            ast::Expr::RefExpr(reference) => (reference.expr()?, node.text_range()),
            ast::Expr::MethodCallExpr(call) => {
                let receiver = call.receiver()?;
                let range = receiver.syntax().text_range();
                (receiver, range)
            },
            ast::Expr::IndexExpr(index) => (index.base()?, node.text_range()),
            _ => return None,
        };
        let path = place(expression)?;
        if let Some(qualifier) = path.qualifier()
            && let Some(name) = qualifier.segment()?.name_ref()
            && node.ancestors().any(|ancestor| {
                let parameters = ast::Fn::cast(ancestor.clone())
                    .and_then(|item| item.generic_param_list())
                    .or_else(|| {
                        ast::Impl::cast(ancestor.clone()).and_then(|item| item.generic_param_list())
                    })
                    .or_else(|| {
                        ast::Trait::cast(ancestor).and_then(|item| item.generic_param_list())
                    });
                parameters.is_some_and(|parameters| {
                    parameters.generic_params().any(|parameter| {
                        matches!(parameter, ast::GenericParam::TypeParam(item)
                            if item.name().is_some_and(|item| item.text() == name.text()))
                    })
                })
            })
        {
            return None;
        }
        let name = path.segment()?.name_ref()?.text().to_string();
        Some(Self {
            range,
            name,
            expression: node.text_range(),
            qualified: path.qualifier().is_some(),
        })
    }

    #[must_use]
    pub fn likely_constant(&self) -> bool {
        self.qualified || self.name.chars().next().is_some_and(char::is_uppercase)
    }

    #[must_use]
    pub fn names_constant(&self, name: &str) -> bool {
        self.name == name
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.expression, Want::BorrowInteriorMutableConst)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        let Answer::Spans(spans) = facts.answer(question.span, question.want)? else {
            return None;
        };
        let [span] = spans.as_slice() else {
            return None;
        };
        let range = TextRange::new(span.start.into(), span.end.into());
        self.expression.contains_range(range).then_some(Candidate {
            lint: &LINT,
            range,
            message: "borrow of a named constant with interior mutability",
        })
    }
}

fn place(mut expr: ast::Expr) -> Option<ast::Path> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Unrecognized projections cannot identify a constant path"
    )]
    loop {
        expr = match expr {
            ast::Expr::PathExpr(path) => return path.path(),
            ast::Expr::ParenExpr(paren) => paren.expr()?,
            ast::Expr::FieldExpr(field) => field.expr()?,
            ast::Expr::IndexExpr(index) => index.base()?,
            ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
                prefix.expr()?
            },
            _ => return None,
        };
    }
}

#[cfg(test)]
#[path = "tests/borrow_interior_mutable_const.rs"]
mod tests;
