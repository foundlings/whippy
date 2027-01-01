//! Manual integer bounds before checked primitive conversions.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::checked_conversions",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

const UNSIGNED: [&str; 6] = ["u8", "u16", "u32", "u64", "u128", "usize"];
const SIGNED: [&str; 6] = ["i8", "i16", "i32", "i64", "i128", "isize"];
const INTEGERS: [&str; 12] = ["i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize"];

pub struct Site { pub range: TextRange, kind: Kind }
enum Kind {
    Upper { parameter: Ask, parameter_type: Ask, boundary: Ask, target_type: Ask },
    Both { local: Ask, local_type: Ask, same_local: Ask, upper: Ask, lower: Ask, target_type: Ask },
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if in_const_context(node) { return None; }
        let comparison = ast::BinExpr::cast(node.clone())?;
        if comparison.op_token()?.text() == "&&" { return Self::lower_pair(node, comparison); }
        if comparison.op_token()?.text() != "<=" { return None; }
        let left = comparison.lhs()?;
        let right = comparison.rhs()?;
        if !matches!(left, ast::Expr::PathExpr(_)) { return None; }
        let (boundary, target_type) = maximum_cast(&right)?;
        Some(Self { range: comparison.syntax().text_range(), kind: Kind::Upper {
            parameter: ask(left.syntax().text_range(), Want::Parameter),
            parameter_type: ask(left.syntax().text_range(), Want::Type),
            boundary: ask(boundary, Want::IntegerBoundary),
            target_type: ask(target_type, Want::Type),
        } })
    }

    fn lower_pair(node: &SyntaxNode, pair: ast::BinExpr) -> Option<Self> {
        let left = ast::BinExpr::cast(pair.lhs()?.syntax().clone())?;
        let right = ast::BinExpr::cast(pair.rhs()?.syntax().clone())?;
        let (upper, lower) = if left.op_token()?.text() == "<=" && right.op_token()?.text() == ">=" { (left, right) }
            else if right.op_token()?.text() == "<=" && left.op_token()?.text() == ">=" { (right, left) }
            else { return None };
        let upper_local = upper.lhs()?;
        let lower_local = lower.lhs()?;
        if !matches!(upper_local, ast::Expr::PathExpr(_)) || !matches!(lower_local, ast::Expr::PathExpr(_)) { return None; }
        let (upper_boundary, upper_type) = maximum_cast(&upper.rhs()?)?;
        let (lower_boundary, lower_type) = minimum_cast(&lower.rhs()?)?;
        if upper_type != lower_type { return None; }
        Some(Self { range: node.text_range(), kind: Kind::Both {
            local: ask(upper_local.syntax().text_range(), Want::Parameter),
            local_type: ask(upper_local.syntax().text_range(), Want::Type),
            same_local: ask(upper_local.syntax().text_range(), Want::SameLocal(ask(lower_local.syntax().text_range(), Want::Type).span)),
            upper: ask(upper_boundary, Want::IntegerBoundary),
            lower: ask(lower_boundary, Want::IntegerBoundary),
            target_type: ask(upper_type, Want::Type),
        } })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        match self.kind {
            Kind::Upper { parameter, parameter_type, boundary, target_type } => vec![parameter, parameter_type, boundary, target_type],
            Kind::Both { local, local_type, same_local, upper, lower, target_type } => vec![local, local_type, same_local, upper, lower, target_type],
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let accepted = match self.kind {
            Kind::Upper { parameter, parameter_type, boundary, target_type } => facts.answer(parameter.span, parameter.want) == Some(&Answer::Holds(true))
                && facts.answer(boundary.span, boundary.want) == Some(&Answer::Holds(true))
                && matches!(facts.type_of(parameter_type.span), Some(Type::Integer(ref ty)) if UNSIGNED.contains(&ty.as_str()))
                && matches!(facts.type_of(target_type.span), Some(Type::Integer(_))),
            Kind::Both { local, local_type, same_local, upper, lower, target_type } => facts.answer(local.span, local.want) == Some(&Answer::Holds(true))
                && facts.answer(same_local.span, same_local.want) == Some(&Answer::Holds(true))
                && facts.answer(upper.span, upper.want) == Some(&Answer::Holds(true))
                && facts.answer(lower.span, lower.want) == Some(&Answer::Holds(true))
                && matches!((facts.type_of(local_type.span), facts.type_of(target_type.span)), (Some(Type::Integer(from)), Some(Type::Integer(to))) if SIGNED.contains(&from.as_str()) && SIGNED.contains(&to.as_str()) && from != to),
        };
        accepted.then_some(Candidate { lint: &LINT, range: self.range, message: "checked cast can be simplified" })
    }
}

fn in_const_context(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| matches!(ancestor.kind(), SyntaxKind::CONST | SyntaxKind::STATIC | SyntaxKind::CONST_ARG | SyntaxKind::ARRAY_TYPE | SyntaxKind::VARIANT)
        || ast::Fn::cast(ancestor.clone()).is_some_and(|function| function.syntax().children_with_tokens().any(|child| child.kind() == SyntaxKind::CONST_KW)))
}
fn ask(range: TextRange, want: Want) -> Ask { Ask { span: Span { start: range.start().into(), end: range.end().into() }, want } }
fn boundary_cast(expression: &ast::Expr, signed: bool, member: &str, method: &str) -> Option<(TextRange, TextRange)> {
    let ast::Expr::CastExpr(cast) = expression else { return None };
    let target = cast.ty()?;
    let target_name = target.syntax().text().to_string();
    let allowed = if signed { &SIGNED[..] } else { &INTEGERS[..] };
    if !allowed.contains(&target_name.as_str()) { return None; }
    let value = cast.expr()?;
    let compact = value.syntax().text().to_string().chars().filter(|character| !character.is_whitespace()).collect::<String>();
    let (primitive, item) = compact.split_once("::")?;
    let source_allowed = if signed { &SIGNED[..] } else { &INTEGERS[..] };
    (source_allowed.contains(&primitive) && (item == member || item == method)).then_some((value.syntax().text_range(), target.syntax().text_range()))
}
fn maximum_cast(expression: &ast::Expr) -> Option<(TextRange, TextRange)> { boundary_cast(expression, false, "MAX", "max_value()") }
fn minimum_cast(expression: &ast::Expr) -> Option<(TextRange, TextRange)> { boundary_cast(expression, true, "MIN", "min_value()") }

#[cfg(test)]
#[path = "tests/checked_conversions.rs"]
mod tests;
