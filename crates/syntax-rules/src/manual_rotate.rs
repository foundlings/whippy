use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_rotate",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let expression = ast::BinExpr::cast(node.clone())?;
    if expression.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::BitOr) {
        return None;
    }
    let left = shift(expression.lhs()?)?;
    let right = shift(expression.rhs()?)?;
    if left.0 != "<<" || right.0 != ">>" || left.1 != right.1 {
        return None;
    }
    let amount = left.2.trim();
    let right_count = right.2.replace(' ', "");
    let function = node
        .ancestors()
        .find_map(ast::Fn::cast)?
        .syntax()
        .text()
        .to_string();
    let width = [
        ("u8", 8),
        ("u16", 16),
        ("u32", 32),
        ("u64", 64),
        ("u128", 128),
        ("i8", 8),
        ("i16", 16),
        ("i32", 32),
        ("i64", 64),
        ("i128", 128),
    ]
    .into_iter()
    .find_map(|(ty, width)| function.contains(&format!(": {ty}")).then_some(width))?;
    if right_count != format!("{width}-{amount}") {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "there is no need to manually implement bit rotation",
    })
}

fn shift(expression: ast::Expr) -> Option<(&'static str, String, String)> {
    let expression = match expression {
        ast::Expr::ParenExpr(paren) => paren.expr()?,
        expression => expression,
    };
    let shift = ast::BinExpr::cast(expression.syntax().clone())?;
    let direction = match shift.op_kind()? {
        ast::BinaryOp::ArithOp(ast::ArithOp::Shl) => "<<",
        ast::BinaryOp::ArithOp(ast::ArithOp::Shr) => ">>",
        _ => return None,
    };
    Some((
        direction,
        simple_text(shift.lhs()?).replace(' ', ""),
        simple_text(shift.rhs()?),
    ))
}

fn simple_text(mut expression: ast::Expr) -> String {
    while let Some(paren) = ast::ParenExpr::cast(expression.syntax().clone()) {
        let Some(inner) = paren.expr() else {
            break;
        };
        expression = inner;
    }
    expression.syntax().text().to_string()
}

#[cfg(test)]
#[path = "tests/manual_rotate.rs"]
mod tests;
