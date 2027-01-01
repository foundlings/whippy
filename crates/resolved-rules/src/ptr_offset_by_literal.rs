//! Literal arguments to raw pointer offset methods.

use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_evidence::PointerCheck;
use whippy_levels::{Level, Lint};
use crate::pointer_site::{Site, ungroup};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ptr_offset_by_literal",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "use of a pointer offset method with a literal";

pub struct LiteralOffsetEdit {
    pub call: TextRange,
    pub changes: Vec<crate::SourceEdit>,
    pub message: String,
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<(Site, Option<LiteralOffsetEdit>)> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let method = call.name_ref()?;
    let method_name = match method.text() {
        "offset" => "offset",
        "wrapping_offset" => "wrapping_offset",
        _ => return None,
    };
    let mut arguments = call.arg_list()?.args();
    let argument = arguments.next()?;
    if arguments.next().is_some() {
        return None;
    }
    let literal = literal(&argument)?;
    let receiver = call.receiver()?;
    let site = Site::new(
        node,
        node,
        PointerCheck::PointerOffsetLiteral,
        &LINT,
        MESSAGE,
    )
    .with_minimum(node, (1, 26))?;
    let call_range = call.syntax().text_range();
    let edit = if literal.zero {
        let range = TextRange::new(receiver.syntax().text_range().end(), call_range.end());
        if contains_comment(node, range) {
            return Some((
                site,
                Some(LiteralOffsetEdit {
                    call: call_range,
                    changes: Vec::new(),
                    message: format!("use of `{method_name}` with zero"),
                }),
            ));
        }
        LiteralOffsetEdit {
            call: call_range,
            changes: vec![crate::SourceEdit {
                range,
                replacement: String::new(),
            }],
            message: format!("use of `{method_name}` with zero"),
        }
    } else {
        if contains_comment(node, argument.syntax().text_range()) {
            return Some((
                site,
                Some(LiteralOffsetEdit {
                    call: call_range,
                    changes: Vec::new(),
                    message: format!("use of `{method_name}` with a literal"),
                }),
            ));
        }
        let replacement = match (method_name, literal.negative) {
            ("offset", false) => "add",
            ("offset", true) => "sub",
            ("wrapping_offset", false) => "wrapping_add",
            ("wrapping_offset", true) => "wrapping_sub",
            _ => return None,
        };
        LiteralOffsetEdit {
            call: call_range,
            changes: vec![
                crate::SourceEdit {
                    range: method.syntax().text_range(),
                    replacement: replacement.to_owned(),
                },
                crate::SourceEdit {
                    range: argument.syntax().text_range(),
                    replacement: literal.magnitude,
                },
            ],
            message: format!("use of `{method_name}` with a literal"),
        }
    };
    Some((site, Some(edit)))
}

fn contains_comment(node: &SyntaxNode, range: TextRange) -> bool {
    let start = range.start() - node.text_range().start();
    let end = range.end() - node.text_range().start();
    let text = node
        .text()
        .slice(TextRange::new(start, end))
        .to_string();
    text.contains("//") || text.contains("/*")
}

struct Literal {
    zero: bool,
    negative: bool,
    magnitude: String,
}

fn literal(expression: &ast::Expr) -> Option<Literal> {
    let mut value = expression.clone();
    let mut negative = false;
    loop {
        let ast::Expr::ParenExpr(paren) = &value else {
            break;
        };
        value = paren.expr()?;
    }
    if let ast::Expr::PrefixExpr(prefix) = &value {
        if prefix.op_kind() != Some(ast::UnaryOp::Neg) {
            return None;
        }
        negative = true;
        let inner = ungroup(prefix.expr()?)?;
        value = inner;
    }
    let ast::Expr::Literal(literal) = value else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    let zero = number.value().ok()? == 0;
    let mut magnitude = literal.syntax().text().to_string();
    while let Some(inner) = magnitude
        .trim()
        .strip_prefix('(')
        .and_then(|text| text.strip_suffix(')'))
    {
        magnitude = inner.trim().to_owned();
    }
    magnitude = magnitude
        .trim_end_matches("isize")
        .trim_end_matches('_')
        .to_owned();
    Some(Literal {
        zero,
        negative,
        magnitude,
    })
}

#[cfg(test)]
#[path = "tests/ptr_offset_by_literal.rs"]
mod tests;
