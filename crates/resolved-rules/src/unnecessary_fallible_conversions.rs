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
    target: Target,
    standard: StandardItem,
}

#[derive(Clone, Copy)]
enum Target {
    Written(&'static str),
    Inferred(Ask),
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (function, primary, argument, standard, target, conversion_range) =
            if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
                if method.name_ref()?.text() != "try_into"
                    || method.arg_list()?.args().next().is_some()
                    || node
                        .descendants()
                        .any(|child| ast::MacroCall::can_cast(child.kind()))
                {
                    return None;
                }
                let receiver = method.receiver()?;
                let primary = method.name_ref()?.syntax().text_range();
                (
                    method.syntax().text_range(),
                    primary,
                    receiver.syntax().text_range(),
                    StandardItem::TryInto,
                    None,
                    method.syntax().text_range(),
                )
            } else if let Some(call) = ast::CallExpr::cast(node.clone()) {
                let ast::Expr::PathExpr(function) = call.expr()? else {
                    return None;
                };
                let path = function.path()?;
                let name = path.segment()?.name_ref()?;
                let standard = match name.text() {
                    "try_from" => StandardItem::TryFrom,
                    "try_into" => StandardItem::TryInto,
                    _ => return None,
                };
                let mut arguments = call.arg_list()?.args();
                let argument = arguments.next()?;
                if arguments.next().is_some()
                    || node
                        .descendants()
                        .any(|child| ast::MacroCall::can_cast(child.kind()))
                {
                    return None;
                }
                let qualifier = path.qualifier()?;
                let written_target = if standard == StandardItem::TryFrom
                    && qualifier.qualifier().is_none()
                {
                    qualifier.segment()?.name_ref().and_then(|name| {
                        [
                            "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128",
                        ]
                        .into_iter()
                        .find(|candidate| name.text() == *candidate)
                    })
                } else {
                    None
                };
                (
                    function.syntax().text_range(),
                    function.syntax().text_range(),
                    argument.syntax().text_range(),
                    standard,
                    written_target,
                    call.syntax().text_range(),
                )
            } else {
                return None;
            };

        let (target, range) = if let Some(name) = target {
            (Target::Written(name), conversion_range)
        } else {
            let outer = ast::MethodCallExpr::cast(node.parent()?)?;
            if outer.receiver()?.syntax() != node {
                return None;
            }
            match (outer.name_ref()?.text(), outer.arg_list()?.args().count()) {
                ("unwrap", 0) | ("expect", 1) => {},
                _ => return None,
            }
            let result = outer.syntax().text_range();
            (
                Target::Inferred(crate::ask(result, Want::Type)),
                TextRange::new(primary.start(), result.end()),
            )
        };
        Some(Self {
            range,
            function,
            argument,
            target,
            standard,
        })
    }

    pub fn asks(self) -> impl Iterator<Item = Ask> {
        let inferred = match self.target {
            Target::Written(_) => None,
            Target::Inferred(ask) => Some(ask),
        };
        [
            crate::ask(self.function, Want::StandardItem(self.standard)),
            crate::ask(self.argument, Want::Type),
        ]
        .into_iter()
        .chain(inferred)
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let standard = crate::ask(self.function, Want::StandardItem(self.standard));
        let argument = crate::ask(self.argument, Want::Type);
        if !facts.holds(standard.span, standard.want) {
            return None;
        }
        let (source_sign, source_width) = fixed_integer(facts.type_of(argument.span)?)?;
        let (target_sign, target_width) = match self.target {
            Target::Written(name) => fixed_integer(&Type::Integer(name.to_owned()))?,
            Target::Inferred(ask) => fixed_integer(facts.type_of(ask.span)?)?,
        };
        let infallible = source_width < target_width
            && (source_sign == Signedness::Unsigned || target_sign == Signedness::Signed);
        infallible.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "use of a fallible conversion when an infallible one could be used",
        })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_fallible_conversions.rs"]
mod tests;
