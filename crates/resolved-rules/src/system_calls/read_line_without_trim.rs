use super::{Questions, Site, asked, inherent};
use ra_ap_syntax::{AstNode, ast};
use ra_ap_syntax::ast::{BinaryOp, CmpOp, HasArgList as _};
use whippy_evidence::{Facts, FileIo, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::read_line_without_trim",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: Level::Deny,
};

pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "read_line" {
        return None;
    }
    let receiver = call.receiver()?;
    let argument = call.arg_list()?.args().next()?;
    if !argument.syntax().text().to_string().starts_with("&mut ") {
        return None;
    }
    let block = call.syntax().ancestors().find_map(ast::BlockExpr::cast)?;
    let local = argument
        .syntax()
        .descendants()
        .find_map(ast::NameRef::cast)?
        .text()
        .to_string();
    let read_range = call.syntax().text_range();
    let first_use = block
        .syntax()
        .descendants()
        .filter_map(ast::NameRef::cast)
        .filter(|name| {
            name.text() == local && name.syntax().text_range().start() > read_range.end()
        })
        .min_by_key(|name| name.syntax().text_range().start())?;
    let method = first_use
        .syntax()
        .ancestors()
        .find_map(ast::MethodCallExpr::cast);
    let (range, result_type) = if let Some(parse) = method.as_ref().filter(|candidate| {
        candidate
            .name_ref()
            .is_some_and(|name| name.text() == "parse")
            && is_direct_receiver(candidate, &local)
    }) {
        (
            parse.name_ref()?.syntax().text_range(),
            Some(asked(
                parse.syntax().text_range(),
                Want::FileIo(FileIo::ReadLineParse),
            )),
        )
    } else if let Some(ends_with) = method.as_ref().filter(|candidate| {
        candidate
            .name_ref()
            .is_some_and(|name| name.text() == "ends_with")
            && is_direct_receiver(candidate, &local)
            && candidate.arg_list().is_some_and(|arguments| {
                let mut values = arguments.args();
                values.next().is_some_and(string_literal_without_newline) && values.next().is_none()
            })
    }) {
        (ends_with.syntax().text_range(), None)
    } else {
        let binary = first_use
            .syntax()
            .ancestors()
            .find_map(ast::BinExpr::cast)
            .filter(|binary| {
                matches!(binary.op_kind(), Some(BinaryOp::CmpOp(CmpOp::Eq { .. })))
                    && ((binary.lhs().is_some_and(|left| is_local(&left, &local))
                        && binary.rhs().is_some_and(string_literal_without_newline))
                        || (binary.rhs().is_some_and(|right| is_local(&right, &local))
                            && binary.lhs().is_some_and(string_literal_without_newline)))
            })?;
        (binary.syntax().text_range(), None)
    };
    Some(Site::new(
        &LINT,
        range,
        "input is parsed without trimming the line ending",
        Questions {
            definition: Some(asked(read_range, Want::Definition)),
            receiver_type: Some(asked(receiver.syntax().text_range(), Want::Type)),
            result_type,
        },
        prove,
    ))
}

fn is_local(expression: &ast::Expr, local: &str) -> bool {
    expression.syntax().text().to_string().trim() == local
}

fn is_direct_receiver(call: &ast::MethodCallExpr, local: &str) -> bool {
    call.receiver()
        .is_some_and(|receiver| is_local(&receiver, local))
}

fn string_literal_without_newline(expression: ast::Expr) -> bool {
    let ast::Expr::Literal(literal) = expression else {
        return false;
    };
    let ast::LiteralKind::String(string) = literal.kind() else {
        return false;
    };
    string
        .value()
        .ok()
        .is_some_and(|value| !value.ends_with('\n'))
}

fn prove(facts: &Facts, asks: Questions) -> bool {
    let Some(definition_ask) = asks.definition else {
        return false;
    };
    ["io::stdio::Stdin", "io::Stdin"]
        .into_iter()
        .any(|path| inherent(facts.definition(definition_ask.span), path, "read_line"))
        && asks.receiver_type.is_some_and(|ask| {
            matches!(
                facts.type_of(ask.span),
                Some(whippy_evidence::Type::Adt {
                    origin: whippy_evidence::Origin::Builtin,
                    path,
                    ..
                }) if path == "io::stdio::Stdin" || path == "io::Stdin"
            )
        })
        && asks
            .result_type
            .is_none_or(|ask| facts.holds(ask.span, ask.want))
}

#[cfg(test)]
#[path = "tests/read_line_without_trim.rs"]
mod tests;
