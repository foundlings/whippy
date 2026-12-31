use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_evidence::{MacroOperand, Want};
use whippy_levels::{Level, Lint};

use crate::format_calls::{Check, question};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_assert_eq",
    groups: &["clippy::pedantic"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub(crate) struct Edit {
    pub(crate) range: TextRange,
    pub(crate) replacement: &'static str,
}

#[derive(Clone, Copy)]
pub(crate) struct Edits {
    pub(crate) call: TextRange,
    pub(crate) changes: [Edit; 2],
}

pub(crate) fn check(
    call: &ast::MacroCall,
    condition: &ast::Expr,
    range: TextRange,
    operand: TextRange,
    name: &str,
    constant: bool,
) -> Option<Check> {
    if generated_assertion(call) {
        return None;
    }
    let ast::Expr::BinExpr(binary) = condition else {
        return None;
    };
    let Some(ast::BinaryOp::CmpOp(ast::CmpOp::Eq { .. })) = binary.op_kind() else {
        return None;
    };
    if constant {
        return None;
    }
    Some(Check {
        lint: &LINT,
        message: match name {
            "assert" => "used `assert!` with an equality comparison",
            "debug_assert" => "used `debug_assert!` with an equality comparison",
            _ => return None,
        },
        range,
        evidence: Some(question(
            operand,
            Want::MacroOperand(MacroOperand::AssertionComparison),
        )),
    })
}

pub(crate) fn edits(
    condition: &ast::Expr,
    call: &ast::MacroCall,
    source: impl Fn(TextRange) -> Option<TextRange>,
) -> Option<Edits> {
    if generated_assertion(call) {
        return None;
    }
    let text = condition.syntax().text().to_string();
    if text.contains("//") || text.contains("/*") {
        return None;
    }
    let ast::Expr::BinExpr(binary) = condition else {
        return None;
    };
    let Some(ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated })) = binary.op_kind() else {
        return None;
    };
    let left = source(binary.lhs()?.syntax().text_range())?;
    let right = source(binary.rhs()?.syntax().text_range())?;
    let name = call.path()?.segment()?.name_ref()?;
    let insertion = name.syntax().text_range().end();
    Some(Edits {
        call: call.syntax().text_range(),
        changes: [
            Edit {
                range: TextRange::new(insertion, insertion),
                replacement: if negated { "_ne" } else { "_eq" },
            },
            Edit {
                range: TextRange::new(left.end(), right.start()),
                replacement: ", ",
            },
        ],
    })
}

fn generated_assertion(call: &ast::MacroCall) -> bool {
    call.syntax().ancestors().skip(1).any(|ancestor| {
        ast::MacroRules::can_cast(ancestor.kind()) || ast::MacroCall::can_cast(ancestor.kind())
    })
}

#[cfg(test)]
#[path = "tests/manual_assert_eq.rs"]
mod tests;
