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
    if matches!(call.name_ref()?.text(), "split" | "splitn")
        && let ast::Expr::BinExpr(binary) = &body
        && matches!(
            binary.op_kind()?,
            ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated: false })
        )
        && let (ast::Expr::PathExpr(left), ast::Expr::PathExpr(right)) =
            (binary.lhs()?, binary.rhs()?)
    {
        let lhs = left.path()?.as_single_name_ref()?;
        let rhs = right.path()?.as_single_name_ref()?;
        let (binding, name) = match (lhs.text() == parameter, rhs.text() == parameter) {
            (true, false) => (right, rhs),
            (false, true) => (left, lhs),
            _ => return None,
        };
        let span = range(&pattern);
        return Some(
            Site::new(
                &LINT,
                span,
                "this manual char comparison can be written more succinctly",
                [
                    fact(call, StringFact::StringOrStrMethod),
                    fact(&receiver, StringFact::StringLike),
                    fact(&binding, StringFact::Character),
                ],
            )
            .with_machine_edit(span, name.text().to_string()),
        );
    }
    let text = body.syntax().text().to_string().replace(' ', "");
    let left = format!("{parameter}==");
    let right = format!("=={parameter}");
    if !text.split("||").all(|part| {
        part.strip_prefix(left.as_str())
            .is_some_and(|literal| literal.starts_with('\'') && literal.ends_with('\''))
            || part
                .strip_prefix(right.as_str())
                .is_some_and(|literal| literal.starts_with('\'') && literal.ends_with('\''))
    }) {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(&pattern),
        "this manual char comparison can be written more succinctly",
        [
            fact(call, StringFact::StringOrStrMethod),
            fact(&receiver, StringFact::StringLike),
        ],
    ))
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
