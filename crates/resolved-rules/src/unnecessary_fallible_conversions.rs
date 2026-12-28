use crate::cast_lossless::{Signedness, fixed_integer};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_fallible_conversions",
    groups: &["clippy::default", "clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    function: TextRange,
    argument: TextRange,
    target: &'static str,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        if node
            .descendants()
            .any(|child| ast::MacroCall::can_cast(child.kind()))
        {
            return None;
        }
        let ast::Expr::PathExpr(function) = call.expr()? else {
            return None;
        };
        let path = function.path()?;
        if path.segment()?.name_ref()?.text() != "try_from" {
            return None;
        }
        let qualifier = path.qualifier()?;
        if qualifier.qualifier().is_some() {
            return None;
        }
        let target = match qualifier.segment()?.name_ref()?.text() {
            "i8" => "i8",
            "i16" => "i16",
            "i32" => "i32",
            "i64" => "i64",
            "i128" => "i128",
            "u8" => "u8",
            "u16" => "u16",
            "u32" => "u32",
            "u64" => "u64",
            "u128" => "u128",
            _ => return None,
        };
        let mut arguments = call.arg_list()?.args();
        let argument = arguments.next()?;
        if arguments.next().is_some() {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            function: function.syntax().text_range(),
            argument: argument.syntax().text_range(),
            target,
        })
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 2] {
        [
            crate::ask(self.function, Want::StandardItem(StandardItem::TryFrom)),
            crate::ask(self.argument, Want::Type),
        ]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let [function, argument] = self.asks();
        if !facts.holds(function.span, function.want) {
            return None;
        }
        let Type::Integer(source) = facts.type_of(argument.span)? else {
            return None;
        };
        let (source_sign, source_width) = fixed_integer(&Type::Integer(source.clone()))?;
        let (target_sign, target_width) = fixed_integer(&Type::Integer(self.target.to_owned()))?;
        let infallible = source_width < target_width
            && (source_sign == Signedness::Unsigned || target_sign == Signedness::Signed);
        infallible.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "use of a fallible conversion when an infallible conversion is available",
        })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_fallible_conversions.rs"]
mod tests;
