//! Mismatched directly written assignment operators in standard implementations.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::suspicious_op_assign_impl",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let expression = ast::BinExpr::cast(node.clone())?;
    if matches!(
        expression.op_kind(),
        Some(ast::BinaryOp::Assignment { op: None })
    ) {
        return None;
    }
    let implementation = node.ancestors().find_map(ast::Impl::cast)?;
    let trait_name = implementation
        .trait_()?
        .syntax()
        .text()
        .to_string()
        .replace(' ', "");
    let short_name = trait_name.rsplit("::").next()?;
    let root = node.ancestors().last()?;
    let standard_path =
        trait_name.starts_with("std::ops::") || trait_name.starts_with("core::ops::");
    let standard_import = root.descendants().filter_map(ast::Use::cast).any(|item| {
        let written = item
            .syntax()
            .text()
            .to_string()
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>();
        let exact = format!("usestd::ops::{short_name};");
        let core = format!("usecore::ops::{short_name};");
        let std_group = written
            .strip_prefix("usestd::ops::{")
            .and_then(|group| group.strip_suffix("};"));
        let core_group = written
            .strip_prefix("usecore::ops::{")
            .and_then(|group| group.strip_suffix("};"));
        written == exact
            || written == core
            || std_group.is_some_and(|group| group.split(',').any(|member| member == short_name))
            || core_group.is_some_and(|group| group.split(',').any(|member| member == short_name))
    });
    if !(standard_path || standard_import) {
        return None;
    }
    let expected = match short_name {
        "AddAssign" => "+",
        "SubAssign" => "-",
        "MulAssign" => "*",
        "DivAssign" => "/",
        "RemAssign" => "%",
        "BitAndAssign" => "&",
        "BitOrAssign" => "|",
        "BitXorAssign" => "^",
        "ShlAssign" => "<<",
        "ShrAssign" => ">>",
        _ => return None,
    };
    let op = expression.op_token()?;
    let actual = op.text();
    let actual = actual.strip_suffix('=').unwrap_or(actual);
    let function = node.ancestors().find_map(ast::Fn::cast)?;
    let body = function.body()?;
    let binary_count = body
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .filter(|binary| {
            !matches!(
                binary.op_kind(),
                Some(ast::BinaryOp::Assignment { op: None })
            )
        })
        .count();
    let unary_count = body
        .syntax()
        .descendants()
        .filter_map(ast::PrefixExpr::cast)
        .filter(|prefix| {
            prefix
                .op_token()
                .is_some_and(|token| matches!(token.text(), "!" | "-"))
        })
        .count();
    if actual == expected
        || !((binary_count == 1 && unary_count == 0) || (binary_count == 0 && unary_count == 1))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: op.text_range(),
        message: "suspicious arithmetic operator in assignment trait implementation",
    })
}

#[cfg(test)]
#[path = "tests/suspicious_op_assign_impl.rs"]
mod tests;
