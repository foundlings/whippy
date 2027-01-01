//! Adjacent assignments swap two proven places through a temporary.
use crate::{
    assignment_binding::{known_index_root, resolve},
    assignment_sequence::{const_context, declaration, next},
    assignment_syntax::{Assignment, local_name, mentions_local, same_place},
    msrv,
};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_swap",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    pub message: String,
    pub replacement: String,
    ask: Ask,
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let first = ast::Stmt::cast(node.clone())?;
    let second = next(&first)?;
    let third = next(&second)?;
    let second_assignment = Assignment::statement(&second)?;
    let third_assignment = Assignment::statement(&third)?;
    if let Some((temporary, saved)) = declaration(&first) {
        if const_context(node) && !msrv::supports_at(node, (1, 85))
            || !second_assignment.plain()
            || !third_assignment.plain()
            || !same_place(&saved, &second_assignment.target)
            || !same_place(&second_assignment.value, &third_assignment.target)
            || local_name(&third_assignment.value).as_ref() != Some(&temporary)
            || mentions_local(&saved, &temporary)
        {
            return None;
        }
    } else {
        let first_assignment = Assignment::statement(&first)?;
        if [
            first_assignment.operator,
            second_assignment.operator,
            third_assignment.operator,
        ] != [Some(ast::ArithOp::BitXor); 3]
            || !same_place(&first_assignment.target, &second_assignment.value)
            || !same_place(&first_assignment.target, &third_assignment.target)
            || !same_place(&first_assignment.value, &second_assignment.target)
            || !same_place(&first_assignment.value, &third_assignment.value)
        {
            return None;
        }
    }
    replaceable(&second_assignment.target, &third_assignment.target).then_some(Candidate {
        lint: &LINT,
        range: first
            .syntax()
            .text_range()
            .cover(third.syntax().text_range()),
        message: "manual swap of two places",
    })
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let first = ast::Stmt::cast(node.clone())?;
        let second = next(&first)?;
        let third = next(&second)?;
        if const_context(node) {
            return None;
        }
        let (temporary, saved) = declaration(&first)?;
        let second_assignment = Assignment::statement(&second)?;
        let third_assignment = Assignment::statement(&third)?;
        if !second_assignment.plain()
            || !third_assignment.plain()
            || !same_place(&saved, &second_assignment.target)
            || !same_place(&second_assignment.value, &third_assignment.target)
            || local_name(&third_assignment.value).as_ref() != Some(&temporary)
            || mentions_local(&saved, &temporary)
        {
            return None;
        }
        let (root, kind, left, right) = swap_places(&second_assignment.target, &second_assignment.value)?;
        let range = first.syntax().text_range().cover(third.syntax().text_range());
        let ask = Ask {
            span: Span {
                start: root.syntax().text_range().start().into(),
                end: root.syntax().text_range().end().into(),
            },
            want: kind,
        };
        let (message, replacement) = match kind {
            Want::SwapVector => (
                format!("this looks like you are swapping elements of `{root}` manually"),
                format!("{root}.swap({left}, {right});"),
            ),
            Want::SwapRecord => (
                format!("this looks like you are swapping `{left}` and `{right}` manually"),
                format!("std::mem::swap(&mut {left}, &mut {right});"),
            ),
            _ => return None,
        };
        Some(Self {
            range,
            message,
            replacement,
            ask,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.ask.span, self.ask.want) == Some(&Answer::Holds(true))).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "manual swap of two places",
            },
        )
    }
}

fn swap_places(left: &ast::Expr, right: &ast::Expr) -> Option<(ast::Expr, Want, String, String)> {
    if let (ast::Expr::IndexExpr(left_index), ast::Expr::IndexExpr(right_index)) = (left, right) {
        let left_root = left_index.base()?;
        let right_root = right_index.base()?;
        if !same_place(&left_root, &right_root) {
            return None;
        }
        let left_number = crate::assignment_syntax::index_number(&left_index.index()?)?;
        let right_number = crate::assignment_syntax::index_number(&right_index.index()?)?;
        if left_number == right_number || left_number > 1 || right_number > 1 {
            return None;
        }
        let root = local_name(&left_root)?;
        return Some((left_root, Want::SwapVector, root, format!("{left_number}, {right_number}")));
    }
    let (ast::Expr::FieldExpr(left_field), ast::Expr::FieldExpr(right_field)) = (left, right) else {
        return None;
    };
    let left_base = left_field.expr()?;
    let right_base = right_field.expr()?;
    if !same_place(&left_base, &right_base) {
        return None;
    }
    let left_name = left_field.name_ref()?.text().to_string();
    let right_name = right_field.name_ref()?.text().to_string();
    if left_name == right_name {
        return None;
    }
    let ast::Expr::FieldExpr(tuple_field) = left_base else {
        return None;
    };
    if tuple_field.name_ref()?.text() != "0" {
        return None;
    }
    let receiver = tuple_field.expr()?;
    let ast::Expr::PathExpr(_) = receiver else {
        return None;
    };
    let binding = resolve(&receiver)?;
    let initializer = binding.initializer()?;
    let ast::Expr::CallExpr(constructor) = initializer else {
        return None;
    };
    let argument = constructor.arg_list()?.args().next()?;
    let ast::Expr::RefExpr(reference) = argument else {
        return None;
    };
    if reference.mut_token().is_none() || !matches!(reference.expr()?, ast::Expr::RecordExpr(_)) {
        return None;
    }
    let root = local_name(&receiver)?;
    let left = format!("{root}.0.{left_name}");
    let right = format!("{root}.0.{right_name}");
    Some((
        receiver,
        Want::SwapRecord,
        left,
        right,
    ))
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "New expression forms cannot establish a stable place root"
)]
fn root_name(place: &ast::Expr) -> Option<String> {
    let place = crate::tail_position::unparenthesized(place.clone())?;
    match &place {
        ast::Expr::FieldExpr(field) => root_name(&field.expr()?),
        ast::Expr::IndexExpr(index) => root_name(&index.base()?),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
            root_name(&prefix.expr()?)
        },
        _ => local_name(&place),
    }
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only tuple and record initializers prove that fields are direct"
)]
fn replaceable(left: &ast::Expr, right: &ast::Expr) -> bool {
    if root_name(left)
        .zip(root_name(right))
        .is_some_and(|(l, r)| l != r)
    {
        return true;
    }
    match (left, right) {
        (ast::Expr::IndexExpr(left), ast::Expr::IndexExpr(right)) => {
            left.base()
                .zip(right.base())
                .is_some_and(|(l, r)| same_place(&l, &r) && known_index_root(&l))
                && !same_place(
                    &ast::Expr::IndexExpr(left.clone()),
                    &ast::Expr::IndexExpr(right.clone()),
                )
        },
        (ast::Expr::FieldExpr(left), ast::Expr::FieldExpr(right)) => {
            let Some((l, r)) = left.expr().zip(right.expr()) else {
                return false;
            };
            let Some((left, right)) = left.name_ref().zip(right.name_ref()) else {
                return false;
            };
            if !same_place(&l, &r) || left.text() == right.text() {
                return false;
            }
            let Some(initializer) = resolve(&l).and_then(|binding| binding.initializer()) else {
                return false;
            };
            match initializer {
                ast::Expr::TupleExpr(_) => {
                    left.text().parse::<usize>().is_ok() && right.text().parse::<usize>().is_ok()
                },
                ast::Expr::RecordExpr(record) => {
                    record.record_expr_field_list().is_some_and(|fields| {
                        [&left, &right].iter().all(|name| {
                            fields.fields().any(|field| {
                                field
                                    .name_ref()
                                    .is_some_and(|field| field.text() == name.text())
                            })
                        })
                    })
                },
                _ => false,
            }
        },
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/manual_swap.rs"]
mod tests;
