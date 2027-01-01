//! Parse assertion arguments once for both collection iterator checks.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use crate::{iter_on_empty_collections as empty, iter_on_single_items as single};

pub fn collect(node: &SyntaxNode, empty: &mut Vec<empty::Site>, single: &mut Vec<single::Site>) {
    let mut record = |call: &ast::MethodCallExpr, range: TextRange| {
        if let Some(mut site) = empty::Site::method(call) {
            site.range = range;
            empty.push(site);
        } else if let Some(mut site) = single::Site::method(call) {
            site.range = range;
            single.push(site);
        }
    };
    if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        record(&call, node.text_range());
        return;
    }
    let Some(macro_call) = ast::MacroCall::cast(node.clone()) else {
        return;
    };
    let Some(name) = macro_call
        .path()
        .and_then(|path| path.segment())
        .and_then(|s| s.name_ref())
    else {
        return;
    };
    if !matches!(name.text(), "assert_eq" | "debug_assert_eq") {
        return;
    }
    let Some(tree) = macro_call.token_tree() else {
        return;
    };
    let base = tree.syntax().text_range().start();
    if !tree.syntax().text().contains_char('.') {
        return;
    }
    let parsed = ast::Expr::parse(
        &format!("f{}", tree.syntax().text()),
        ra_ap_syntax::Edition::CURRENT,
    );
    let Some(ast::Expr::CallExpr(wrapper)) = ast::Expr::cast(parsed.syntax_node()) else {
        return;
    };
    for argument in wrapper.arg_list().into_iter().flat_map(|args| args.args()) {
        for call in argument
            .syntax()
            .descendants()
            .filter_map(ast::MethodCallExpr::cast)
        {
            if let Some(range) = call
                .syntax()
                .text_range()
                .checked_sub(1.into())
                .and_then(|r| r.checked_add(base))
            {
                record(&call, range);
            }
        }
    }
}
