use crate::{
    code_range,
    extraction::ungroup,
    iterator_steps::{Site, no_arguments},
};
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasLoopBody},
};
use whippy_evidence::{IteratorCheck, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::while_let_on_iterator",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(expression: &ast::WhileExpr) -> Option<Site> {
    let ast::Expr::LetExpr(condition) = expression.condition()? else {
        return None;
    };
    if !matches!(condition.pat()?, ast::Pat::TupleStructPat(_)) {
        return None;
    }
    let ast::Expr::MethodCallExpr(next) = ungroup(condition.expr()?)? else {
        return None;
    };
    if !no_arguments(&next, "next") || expression.loop_body().is_none() {
        return None;
    }
    let range = TextRange::new(
        code_range(expression.syntax()).start(),
        condition.syntax().text_range().end(),
    );
    let site = Site::new(
        expression.syntax(), range, &LINT, IteratorCheck::WhileLet,
        "this loop could be written as a `for` loop",
    );
    Some(match header_edits(expression, &condition, &next) {
        Some((edit, borrowed, questions, always_borrow)) =>
            site.with_edits(edit, borrowed, questions, always_borrow),
        None => site,
    })
}

fn header_edits(
    expression: &ast::WhileExpr,
    condition: &ast::LetExpr,
    next: &ast::MethodCallExpr,
) -> Option<(crate::SourceEdit, crate::SourceEdit, Vec<whippy_evidence::Ask>, bool)> {
    let ast::Pat::TupleStructPat(some) = condition.pat()? else { return None };
    let pattern = some.fields().next()
        .map_or_else(|| "_".to_owned(), |field| field.syntax().text().to_string());
    if expression.syntax().ancestors().any(|ancestor| {
        ast::MacroCall::can_cast(ancestor.kind()) || ast::MacroRules::can_cast(ancestor.kind())
    }) {
        return None;
    }
    let receiver = next.receiver()?;
    if !matches!(&receiver, ast::Expr::PathExpr(_)) { return None; }
    let name = receiver.syntax().text().to_string();
    if name != "self" && !name.chars().enumerate().all(|(index, ch)| {
        if index == 0 { ch == '_' || ch.is_alphabetic() }
        else { ch == '_' || ch.is_alphanumeric() }
    }) { return None; }
    let root = expression.syntax().ancestors().last()?;
    if name == "self" {
        let owner = expression.syntax().ancestors().find(|node| {
            ast::Impl::can_cast(node.kind()) || ast::Trait::can_cast(node.kind())
        })?;
        let owner_text = owner.text().to_string();
        let owner_header = owner_text.split('{').next()?;
        let sized_bound = owner_header
            .split(|character: char| !character.is_alphanumeric() && character != '_')
            .any(|word| word == "Sized");
        if owner_header.contains("?Sized")
            || (ast::Trait::can_cast(owner.kind()) && !sized_bound)
        {
            return None;
        }
    }
    let loop_end = expression.syntax().text_range().end();
    let receiver_range = receiver.syntax().text_range();
    if root.descendants().any(|node| {
        ast::MacroCall::cast(node).is_some_and(|call| {
            call.syntax().text_range().start() >= loop_end
                && call.token_tree().is_some_and(|tree| tree.syntax().text().to_string().contains(&name))
        })
    }) { return None; }
    let questions = root.descendants()
        .filter_map(ast::PathExpr::cast)
        .filter(|path| path.syntax().text_range().start() >= loop_end
            && path.syntax().text().to_string() == name)
        .map(|path| crate::ask(path.syntax().text_range(), Want::SameLocal(crate::span(receiver_range))))
        .collect();
    let header = expression.syntax().text().to_string();
    let label = header.find("while").map_or_else(String::new, |end| header[..end].to_owned());
    let range = TextRange::new(code_range(expression.syntax()).start(), condition.syntax().text_range().end());
    Some((
        crate::SourceEdit { range, replacement: format!("{label}for {pattern} in {name}") },
        crate::SourceEdit { range, replacement: format!("{label}for {pattern} in {name}.by_ref()") },
        questions,
        name == "self",
    ))
}

#[cfg(test)]
#[path = "tests/while_let_on_iterator.rs"]
mod tests;
