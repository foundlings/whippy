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
        ("u8", 8_i32),
        ("u16", 16_i32),
        ("u32", 32_i32),
        ("u64", 64_i32),
        ("u128", 128_i32),
        ("i8", 8_i32),
        ("i16", 16_i32),
        ("i32", 32_i32),
        ("i64", 64_i32),
        ("i128", 128_i32),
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
        expression @ (
            ast::Expr::ArrayExpr(_) |
            ast::Expr::AsmExpr(_) |
            ast::Expr::AwaitExpr(_) |
            ast::Expr::BecomeExpr(_) |
            ast::Expr::BinExpr(_) |
            ast::Expr::BlockExpr(_) |
            ast::Expr::BreakExpr(_) |
            ast::Expr::CallExpr(_) |
            ast::Expr::CastExpr(_) |
            ast::Expr::CfgPredExpr(_) |
            ast::Expr::ClosureExpr(_) |
            ast::Expr::ContinueExpr(_) |
            ast::Expr::FieldExpr(_) |
            ast::Expr::ForExpr(_) |
            ast::Expr::FormatArgsExpr(_) |
            ast::Expr::IfExpr(_) |
            ast::Expr::IncludeBytesExpr(_) |
            ast::Expr::IndexExpr(_) |
            ast::Expr::LetExpr(_) |
            ast::Expr::Literal(_) |
            ast::Expr::LoopExpr(_) |
            ast::Expr::MacroExpr(_) |
            ast::Expr::MatchExpr(_) |
            ast::Expr::MethodCallExpr(_) |
            ast::Expr::OffsetOfExpr(_) |
            ast::Expr::PathExpr(_) |
            ast::Expr::PrefixExpr(_) |
            ast::Expr::RangeExpr(_) |
            ast::Expr::RecordExpr(_) |
            ast::Expr::RefExpr(_) |
            ast::Expr::ReturnExpr(_) |
            ast::Expr::TryExpr(_) |
            ast::Expr::TupleExpr(_) |
            ast::Expr::UnderscoreExpr(_) |
            ast::Expr::WhileExpr(_) |
            ast::Expr::YeetExpr(_) |
            ast::Expr::YieldExpr(_)) => expression,
    };
    let shift = ast::BinExpr::cast(expression.syntax().clone())?;
    let direction = match shift.op_kind()? {
        ast::BinaryOp::ArithOp(ast::ArithOp::Shl) => "<<",
        ast::BinaryOp::ArithOp(ast::ArithOp::Shr) => ">>",
        ast::BinaryOp::LogicOp(_)
        | ast::BinaryOp::ArithOp(_)
        | ast::BinaryOp::CmpOp(_)
        | ast::BinaryOp::Assignment { .. } => return None,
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
