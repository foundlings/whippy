use ra_ap_syntax::ast::HasArgList;
use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_retain",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let expression = ast::Expr::cast(node.clone())?;
    let text = expression.syntax().text().to_string();
    if !text.contains(".filter(") || !text.ends_with(".collect()") {
        return None;
    }
    let assignment = expression
        .syntax()
        .ancestors()
        .find_map(ast::BinExpr::cast)?;
    if assignment.op_token()?.text() != "=" {
        return None;
    }
    let owner = expression.syntax().ancestors().find_map(ast::Stmt::cast)?;
    let statement = owner.syntax().text().to_string();
    let left = statement.split('=').next()?.trim();
    let source = text
        .split(".into_iter()")
        .next()
        .or_else(|| text.split(".iter()").next())?
        .trim();
    let filter = expression
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .find(|call| call.name_ref().is_some_and(|name| name.text() == "filter"))?;
    let closure = filter.arg_list()?.args().next()?;
    let ast::Expr::ClosureExpr(closure) = closure else {
        return None;
    };
    let parameter = closure
        .param_list()?
        .params()
        .next()?
        .pat()?
        .syntax()
        .text()
        .to_string();
    let predicate = closure.body()?.syntax().text().to_string();
    if parameter
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        && (predicate.contains(".0") || predicate.contains(".1"))
    {
        return None;
    }
    if retained_method_is_unavailable(&expression) {
        return None;
    }
    (left == source).then_some(Candidate {
        lint: &LINT,
        range: assignment.syntax().text_range(),
        message: "this expression can be written more simply using `.retain()`",
    })
}

fn retained_method_is_unavailable(expression: &ast::Expr) -> bool {
    let Some(function) = expression.syntax().ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    let source = function.syntax().text().to_string();
    let minimum = if source.contains("BinaryHeap") {
        (1, 70)
    } else if source.contains("BTreeMap") || source.contains("BTreeSet") {
        (1, 53)
    } else if source.contains("HashMap") || source.contains("HashSet") {
        (1, 18)
    } else {
        (1, 0)
    };
    let Some(attribute) = source.find("clippy::msrv") else {
        return false;
    };
    let Some(value) = source[attribute..].split('"').nth(1) else {
        return true;
    };
    let mut parts = value.split('.').filter_map(|part| part.parse::<u32>().ok());
    let below = match (parts.next(), parts.next()) {
        (Some(major), Some(minor)) => (major, minor) < minimum,
        _ => true,
    };
    below
}

#[cfg(test)]
#[path = "tests/manual_retain.rs"]
mod tests;
