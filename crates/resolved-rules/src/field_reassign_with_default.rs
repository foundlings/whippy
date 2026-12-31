use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::field_reassign_with_default",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    initializer: TextRange,
}

impl Site {
    pub fn lower(list: &ast::StmtList) -> impl Iterator<Item = Self> + use<> {
        let mut statements = list.statements().peekable();
        std::iter::from_fn(move || {
            while let Some(statement) = statements.next() {
                let ast::Stmt::LetStmt(local) = statement else {
                    continue;
                };
                let Some((name, initializer)) = default_binding(&local) else {
                    continue;
                };
                let mut first = None;
                let mut dependent = false;
                while let Some(assignment) = statements.peek().and_then(|s| field_write(s, &name)) {
                    first.get_or_insert_with(|| code_range(assignment.syntax()));
                    dependent |= assignment.rhs().is_none_or(|rhs| {
                        rhs.syntax()
                            .descendants_with_tokens()
                            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
                            .any(|token| {
                                token.kind() == ra_ap_syntax::SyntaxKind::IDENT
                                    && token.text() == name
                            })
                    });
                    statements.next();
                }
                if !dependent && let Some(range) = first {
                    return Some(Self { range, initializer });
                }
            }
            None
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.initializer, Want::DefaultFieldUpdate)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(facts.answer(self.ask().span, Want::DefaultFieldUpdate),
            Some(whippy_evidence::Answer::Holds(true)))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "field assignment outside of initializer for an instance created with Default::default()",
        })
    }
}

fn is_default_path(call: &ast::CallExpr) -> bool {
    let Some(ast::Expr::PathExpr(path)) = call.expr() else {
        return false;
    };
    path.path().is_some_and(|path| {
        path.segment()
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text() == "default")
    })
}

fn default_binding(local: &ast::LetStmt) -> Option<(String, TextRange)> {
    let ast::Pat::IdentPat(binding) = local.pat()? else {
        return None;
    };
    let ast::Expr::CallExpr(call) = local.initializer()? else {
        return None;
    };
    if call.arg_list()?.args().next().is_some() || !is_default_path(&call) {
        return None;
    }
    Some((
        binding.name()?.text().to_string(),
        call.syntax().text_range(),
    ))
}

fn field_write(statement: &ast::Stmt, name: &str) -> Option<ast::BinExpr> {
    let ast::Stmt::ExprStmt(statement) = statement else {
        return None;
    };
    statement.semicolon_token()?;
    let ast::Expr::BinExpr(assignment) = statement.expr()? else {
        return None;
    };
    if assignment.op_kind()? != (ast::BinaryOp::Assignment { op: None }) {
        return None;
    }
    let ast::Expr::FieldExpr(field) = assignment.lhs()? else {
        return None;
    };
    let ast::Expr::PathExpr(receiver) = field.expr()? else {
        return None;
    };
    (receiver.path()?.as_single_name_ref()?.text() == name).then_some(assignment)
}

#[cfg(test)]
#[path = "tests/field_reassign_with_default.rs"]
mod tests;
