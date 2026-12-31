use crate::string_sites::{self, Requirement, Site};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::{MacroOperand, StringFact};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::format_push_string",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[cfg(test)]
#[path = "tests/format_push_string.rs"]
mod tests;

fn format_requirement(expression: ast::Expr) -> Option<Requirement> {
    let mut expression = expression;
    loop {
        expression = match string_sites::peel(expression)? {
            ast::Expr::RefExpr(reference) => reference.expr()?,
            expression => break expression,
        };
    }
    let ast::Expr::MacroExpr(expression) = expression else {
        return None;
    };
    let call = expression.macro_call()?;
    let path = call.path()?;
    let name = path.segment()?.name_ref()?;
    (name.text() == "format").then_some(Requirement::MacroOperand(
        call.syntax().text_range(),
        MacroOperand::StandardFormat,
    ))
}

pub fn lower(node: &SyntaxNode) -> Option<Site> {
    if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        if call.name_ref()?.text() != "push_str" || call.arg_list()?.args().count() != 1 {
            return None;
        }
        let receiver = string_sites::peel(call.receiver()?)?;
        let argument = call.arg_list()?.args().next()?.expr()?;
        let format = format_requirement(argument)?;
        return Some(Site::new(
            &LINT,
            call.syntax().text_range(),
            "`format!(..)` appended to existing `String`",
            [
                Requirement::Fact(receiver.syntax().text_range(), StringFact::OwnedString),
                format,
            ],
        ));
    }

    let assignment = ast::BinExpr::cast(node.clone())?;
    if !matches!(
        assignment.op_kind()?,
        ast::BinaryOp::Assignment {
            op: Some(ast::ArithOp::Add)
        }
    ) {
        return None;
    }
    let receiver = string_sites::peel(assignment.lhs()?)?;
    let format = format_requirement(assignment.rhs()?)?;
    Some(Site::new(
        &LINT,
        assignment.syntax().text_range(),
        "`format!(..)` appended to existing `String`",
        [
            Requirement::Fact(receiver.syntax().text_range(), StringFact::OwnedString),
            format,
        ],
    ))
}
