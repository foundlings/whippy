use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use ast::{HasAttrs, HasGenericParams, HasName, HasVisibility};

use crate::{
    doc_markup::{Markup, Role},
    documentation::Line,
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_doctest_main",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

fn rust_fence(info: &str) -> bool {
    info.split(|ch: char| ch == ',' || ch.is_whitespace())
        .all(|flag| {
            matches!(
                flag,
                "" | "rust"
                    | "no_run"
                    | "should_panic"
                    | "edition2015"
                    | "edition2018"
                    | "edition2021"
                    | "edition2024"
            )
        })
}

pub fn check(markup: &Markup<'_>, candidates: &mut Vec<Candidate>) {
    let mut opening = None;
    for (index, role) in markup.roles.iter().copied().enumerate() {
        match role {
            Role::Open(info) if rust_fence(info) => opening = Some(index.saturating_add(1)),
            Role::Close => {
                if let Some(start) = opening.take()
                    && let Some(example) = markup.lines.get(start..index)
                {
                    candidates.extend(needless_main(example));
                }
            },
            Role::Open(_) | Role::Prose | Role::Code | Role::Other => {},
        }
    }
}

fn needless_main(lines: &[Line<'_>]) -> Option<Candidate> {
    if !lines.iter().any(|line| line.text.contains("main"))
        || lines
            .iter()
            .any(|line| line.text.trim_start().starts_with('#'))
    {
        return None;
    }
    let mut source = String::new();
    for line in lines {
        source.push_str(line.text);
        source.push('\n');
    }
    let parsed = SourceFile::parse(&source, Edition::CURRENT);
    if !parsed.errors().is_empty() {
        return None;
    }
    let file = parsed.tree();
    let mut items = ast::HasModuleItem::items(&file);
    let ast::Item::Fn(function) = items.next()? else {
        return None;
    };
    if items.next().is_some()
        || function.name()?.text() != "main"
        || function.attrs().next().is_some()
        || function.async_token().is_some()
        || function.const_token().is_some()
        || function.default_token().is_some()
        || function.gen_token().is_some()
        || function.safe_token().is_some()
        || function.unsafe_token().is_some()
        || function.abi().is_some()
        || function.visibility().is_some()
        || function.generic_param_list().is_some()
        || function.body().is_none()
        || function.param_list()?.params().next().is_some()
        || function.ret_type().is_some_and(|ret| {
            !matches!(ret.ty(), Some(ast::Type::TupleType(tuple)) if tuple.fields().next().is_none())
        })
    {
        return None;
    }
    let start = function.fn_token()?.text_range().start();
    let end = function.name()?.syntax().text_range().end();
    let mut remaining = usize::from(start);
    for line in lines {
        if remaining < line.text.len() {
            let range = line.range(remaining, usize::from(end.checked_sub(start)?))?;
            return Some(Candidate {
                lint: &LINT,
                range,
                message: "needless `fn main` in doctest",
            });
        }
        remaining = remaining.checked_sub(line.text.len().saturating_add(1))?;
    }
    None
}

#[cfg(test)]
#[path = "tests/needless_doctest_main.rs"]
mod tests;
