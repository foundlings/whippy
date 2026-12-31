use crate::ask;
use ra_ap_syntax::{AstNode, Edition, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Definition, Facts, Origin, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::zero_repeat_side_effects",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    macro_call: Option<TextRange>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(array) = ast::ArrayExpr::cast(node.clone()) {
            return repeated_array(&array).and_then(|(initializer, zero)| {
                (zero && has_effectful_shape(initializer.syntax())).then_some(Self {
                    range: report_range(node),
                    macro_call: None,
                })
            });
        }
        let call = ast::MacroCall::cast(node.clone())?;
        if call.path()?.as_single_name_ref()?.text() != "vec" {
            return None;
        }
        let tree = call.token_tree()?;
        let syntax = tree.syntax();
        let start = syntax
            .first_token()?
            .text_range()
            .end()
            .checked_sub(syntax.text_range().start())?;
        let end = syntax
            .last_token()?
            .text_range()
            .start()
            .checked_sub(syntax.text_range().start())?;
        if end <= start {
            return None;
        }
        let contents = syntax.text().slice(TextRange::new(start, end));
        let parsed = ast::Expr::parse(&format!("[{contents}]"), Edition::CURRENT);
        if !parsed.errors().is_empty() {
            return None;
        }
        let ast::Expr::ArrayExpr(array) = parsed.tree() else {
            return None;
        };
        let (initializer, zero) = repeated_array(&array)?;
        if !zero || !has_effectful_shape(initializer.syntax()) {
            return None;
        }
        let expression = node.parent().and_then(ast::MacroExpr::cast)?;
        Some(Self {
            range: report_range(expression.syntax()),
            macro_call: Some(node.text_range()),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Option<whippy_evidence::Ask> {
        self.macro_call.map(|range| ask(range, Want::Definition))
    }

    #[must_use]
    pub fn candidate(&self, facts: &Facts) -> Option<Candidate> {
        let standard_vec = self.macro_call.is_none_or(|range| {
            matches!(facts.definition(crate::span(range)), Some(Definition::Macro { origin: Origin::Builtin, path, .. }) if path.ends_with("::vec"))
        });
        standard_vec.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "expression with side effects as the initial value in a zero-sized array initializer",
        })
    }
}

fn repeated_array(array: &ast::ArrayExpr) -> Option<(ast::Expr, bool)> {
    let ast::ArrayExprKind::Repeat {
        initializer: Some(initializer),
        repeat: Some(count),
    } = array.kind()
    else {
        return None;
    };
    Some((initializer, literal_zero(&count)))
}

fn literal_zero(expression: &ast::Expr) -> bool {
    let ast::Expr::Literal(literal) = expression else {
        return false;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return false;
    };
    let (_, digits, _) = number.split_into_parts();
    digits.contains('0') && digits.bytes().all(|digit| matches!(digit, b'0' | b'_'))
}

fn has_effectful_shape(node: &SyntaxNode) -> bool {
    ast::ClosureExpr::can_cast(node.kind())
        || node.descendants().any(|child| {
            ast::MethodCallExpr::can_cast(child.kind())
                || ast::MacroExpr::can_cast(child.kind())
                || ast::CallExpr::cast(child.clone())
                    .is_some_and(|call| !is_some_constructor(&call))
        })
}

fn is_some_constructor(call: &ast::CallExpr) -> bool {
    call.expr()
        .and_then(|expression| ast::PathExpr::cast(expression.syntax().clone()))
        .and_then(|path| path.path())
        .and_then(|path| path.as_single_name_ref())
        .is_some_and(|name| name.text() == "Some")
}

fn report_range(node: &SyntaxNode) -> TextRange {
    let repeated = node.text_range();
    for parent in node.ancestors().skip(1) {
        if let Some(statement) = ast::LetStmt::cast(parent.clone())
            && statement.initializer().is_some_and(|initializer| {
                crate::vector::unparen(initializer)
                    .is_some_and(|expression| expression.syntax().text_range() == repeated)
            })
        {
            return parent.text_range();
        }
        if let Some(assignment) = ast::BinExpr::cast(parent.clone())
            && matches!(assignment.op_kind(), Some(ast::BinaryOp::Assignment { .. }))
            && assignment.rhs().is_some_and(|right| {
                crate::vector::unparen(right)
                    .is_some_and(|expression| expression.syntax().text_range() == repeated)
            })
        {
            return parent.text_range();
        }
        if let Some(statement) = ast::ExprStmt::cast(parent.clone())
            && let Some(expression) = statement.expr()
            && let Some(expression) = crate::vector::unparen(expression)
            && expression.syntax().text_range() == repeated
        {
            return expression.syntax().text_range();
        }
    }
    repeated
}

#[cfg(test)]
#[path = "tests/zero_repeat_side_effects.rs"]
mod tests;
