use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::ast::RangeItem as _;
use ra_ap_syntax::ast::HasLoopBody as _;
use crate::string_sites::{fact, item, method, primitive_method, range, Site};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::{StandardItem, StringFact};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::char_indices_as_byte_indices",
    groups: &["clippy::correctness", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

pub(crate) fn lower(node: &ra_ap_syntax::SyntaxNode) -> Vec<Site> {
    let Some(loop_expr) = ast::ForExpr::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(iterable) = loop_expr.iterable() else {
        return Vec::new();
    };
    let Some(enumerate) = method(iterable, &["enumerate"], 0) else {
        return Vec::new();
    };
    let Some(enumerate_receiver) = enumerate.receiver() else {
        return Vec::new();
    };
    let Some(chars) = method(enumerate_receiver, &["chars"], 0) else {
        return Vec::new();
    };
    let Some(receiver) = chars.receiver() else {
        return Vec::new();
    };
    if !matches!(&receiver, ast::Expr::PathExpr(_)) {
        return Vec::new();
    }
    let Some(pattern) = loop_expr.pat() else {
        return Vec::new();
    };
    let Some(first) = pattern
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast)
        .next()
    else {
        return Vec::new();
    };
    let Some(name) = first.name() else {
        return Vec::new();
    };
    let Some(body) = loop_expr.loop_body() else {
        return Vec::new();
    };
    let receiver_name = receiver.syntax().text().to_string();
    let body_text = body.syntax().text().to_string();
    if body_text.contains(&format!("{receiver_name} ="))
        || body
            .syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
            .any(|binding| {
                binding
                    .name()
                    .is_some_and(|name| name.text().to_string() == receiver_name)
            })
    {
        return Vec::new();
    }
    let index_name = if ast::TuplePat::can_cast(pattern.syntax().kind()) {
        name.syntax().text().to_string()
    } else {
        format!("{}.0", name.syntax().text())
    };
    let receiver_text = receiver.syntax().text().to_string();
    let mut sites = Vec::new();
    for index in body.syntax().descendants().filter_map(ast::IndexExpr::cast) {
        let Some(base) = index.base() else {
            continue;
        };
        if base.syntax().text().to_string() != receiver_text {
            continue;
        }
        let Some(ast::Expr::RangeExpr(bounds)) = index.index() else {
            continue;
        };
        for endpoint in [bounds.start(), bounds.end()].into_iter().flatten() {
            if endpoint.syntax().text().to_string() == index_name {
                sites.push(index_site(&enumerate, &chars, &receiver, range(&endpoint)));
            }
        }
    }
    for call in body
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
    {
        let Some(name) = call.name_ref() else {
            continue;
        };
        let method_name = match name.text() {
            "ceil_char_boundary" => "ceil_char_boundary",
            "floor_char_boundary" => "floor_char_boundary",
            "get" => "get",
            "get_mut" => "get_mut",
            "get_unchecked" => "get_unchecked",
            "get_unchecked_mut" => "get_unchecked_mut",
            "index" => "index",
            "index_mut" => "index_mut",
            "is_char_boundary" => "is_char_boundary",
            "slice_mut_unchecked" => "slice_mut_unchecked",
            "slice_unchecked" => "slice_unchecked",
            "split_at" => "split_at",
            "split_at_checked" => "split_at_checked",
            "split_at_mut" => "split_at_mut",
            "split_at_mut_checked" => "split_at_mut_checked",
            _ => continue,
        };
        let Some(call_receiver) = call.receiver() else {
            continue;
        };
        if call_receiver.syntax().text().to_string() != receiver_text {
            continue;
        }
        let Some(argument) = call.arg_list().and_then(|args| args.args().next()) else {
            continue;
        };
        if argument.syntax().text().to_string() != index_name {
            continue;
        }
        sites.push(Site::new(
            &LINT,
            range(&argument),
            "passing a character position to a method that expects a byte index",
            [
                fact(&enumerate, StringFact::IteratorMethod),
                fact(&chars, StringFact::StringOrStrMethod),
                fact(&receiver, StringFact::StringLike),
                item(&enumerate, StandardItem::IteratorMethod),
                primitive_method(&call, method_name),
            ],
        ));
    }
    sites
}

fn index_site(
    enumerate: &ast::MethodCallExpr,
    chars: &ast::MethodCallExpr,
    receiver: &ast::Expr,
    site_range: ra_ap_syntax::TextRange,
) -> Site {
    Site::new(
        &LINT,
        site_range,
        "indexing into a string with a character position where a byte index is expected",
        [
            fact(enumerate, StringFact::IteratorMethod),
            fact(chars, StringFact::StringOrStrMethod),
            fact(receiver, StringFact::StringLike),
            item(enumerate, StandardItem::IteratorMethod),
        ],
    )
}

#[cfg(test)]
#[path = "tests/char_indices_as_byte_indices.rs"]
mod tests;
