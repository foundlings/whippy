use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{
    AstNode, AstToken, SyntaxKind,
    ast::{self, HasArgList},
};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_pattern_char_comparison",
    groups: &["clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !crate::written_msrv::supports_at(call.syntax(), (1, 58)) {
        return None;
    }
    let receiver = call.receiver()?;
    let arguments = call.arg_list()?;
    let pattern = arguments.args().last()?;
    let ast::Expr::ClosureExpr(ref closure) = pattern else {
        return None;
    };
    let body = closure.body()?;
    let parameter = closure
        .param_list()?
        .params()
        .next()?
        .pat()?
        .syntax()
        .text()
        .to_string();
    if let ast::Expr::MacroExpr(invocation) = &body {
        if matches_literal_alternatives(invocation, &parameter)? {
            return Some(Site::new(
                &LINT,
                range(&pattern),
                "this manual char comparison can be written more succinctly",
                [
                    fact(call, StringFact::StringOrStrMethod),
                    fact(&receiver, StringFact::StringLike),
                ],
            ));
        }
        return None;
    }
    if !matches!(call.name_ref()?.text(), "split" | "splitn") {
        return None;
    }
    let comparison = &body;
    let (left, right) = equality_operands(comparison)?;
    if left != parameter && right != parameter {
        return None;
    }
    let other = if left == parameter { right } else { left };
    let other_expr = comparison
        .syntax()
        .descendants()
        .filter_map(ast::PathExpr::cast)
        .find(|path| path.syntax().text().to_string().replace(' ', "") == other);
    if other.starts_with('\'') {
        let literal = comparison
            .syntax()
            .descendants_with_tokens()
            .find_map(|element| element.into_token().and_then(ast::Char::cast))?;
        if literal.value().is_err() {
            return None;
        }
    }
    let mut requirements = vec![
        fact(call, StringFact::StringOrStrMethod),
        fact(&receiver, StringFact::StringLike),
    ];
    if !other.starts_with('\'') {
        requirements.push(fact(&other_expr?, StringFact::Character));
    }
    let site = Site::new(
        &LINT,
        range(&pattern),
        "this manual char comparison can be written more succinctly",
        requirements,
    );
    if other.starts_with('\'') {
        Some(site)
    } else {
        Some(site.with_machine_edit(range(&pattern), other))
    }
}

fn equality_operands(expression: &ast::Expr) -> Option<(String, String)> {
    let ast::Expr::BinExpr(binary) = expression else {
        return None;
    };
    if binary.op_kind()? != ast::BinOp::Eq {
        return None;
    }
    Some((compact(binary.lhs()?), compact(binary.rhs()?)))
}

fn compact(expression: ast::Expr) -> String {
    expression.syntax().text().to_string().replace(' ', "")
}

fn matches_literal_alternatives(invocation: &ast::MacroExpr, parameter: &str) -> Option<bool> {
    let call = invocation.macro_call()?;
    if call.path()?.as_single_name_ref()?.text() != "matches" {
        return None;
    }
    let tree = call.token_tree()?;
    let mut parts = tree
        .syntax()
        .children_with_tokens()
        .filter(|element| !element.kind().is_trivia());
    let opening = parts.next()?.kind();
    let closing = if opening == SyntaxKind::L_PAREN {
        SyntaxKind::R_PAREN
    } else if opening == SyntaxKind::L_BRACK {
        SyntaxKind::R_BRACK
    } else if opening == SyntaxKind::L_CURLY {
        SyntaxKind::R_CURLY
    } else {
        return None;
    };
    if parts.next()?.into_token()?.text() != parameter || parts.next()?.kind() != SyntaxKind::COMMA
    {
        return Some(false);
    }
    let mut next = parts.next()?;
    if next.kind() == SyntaxKind::PIPE {
        next = parts.next()?;
    }
    loop {
        let literal = ast::Char::cast(next.into_token()?)?;
        if literal.value().is_err() {
            return Some(false);
        }
        let separator = parts.next()?.kind();
        if separator == closing {
            return Some(parts.next().is_none());
        }
        if separator == SyntaxKind::COMMA {
            return Some(parts.next()?.kind() == closing && parts.next().is_none());
        }
        if separator == SyntaxKind::PIPE {
            next = parts.next()?;
        } else {
            return Some(false);
        }
    }
}

#[cfg(test)]
#[path = "tests/manual_pattern_char_comparison.rs"]
mod tests;
