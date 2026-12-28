//! Enumerate possible mutation sites in written syntax. Conservative on
//! method dispatch, macro arguments and compound places.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast};

pub(crate) fn observe(node: &SyntaxNode, mut record: impl FnMut(&str)) {
    let place = if let Some(binary) = ast::BinExpr::cast(node.clone()) {
        if !matches!(binary.op_kind(), Some(ast::BinaryOp::Assignment { .. })) {
            return;
        }
        binary.lhs()
    } else if let Some(borrow) = ast::RefExpr::cast(node.clone()) {
        if borrow.mut_token().is_none() {
            return;
        }
        borrow.expr()
    } else if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
        method.receiver()
    } else {
        if let Some(call) = ast::MacroCall::cast(node.clone())
            && let Some(tree) = call.token_tree()
        {
            for token in tree
                .syntax()
                .descendants_with_tokens()
                .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            {
                if token.kind() == SyntaxKind::IDENT {
                    record(token.text());
                }
            }
        }
        return;
    };
    if let Some(place) = place {
        for path in place.syntax().descendants().filter_map(ast::PathExpr::cast) {
            if let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) {
                record(name.text());
            }
        }
    }
}
