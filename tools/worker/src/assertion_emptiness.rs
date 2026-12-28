//! Resolve the condition of a directly written core assertion.
use ra_ap_hir::{LangItem, Semantics, Trait, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    ast::{self, HasArgList},
    AstNode, Edition, SourceFile, SyntaxToken, TextRange,
};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    let item = sema.resolve_macro_call(&call).ok_or(Reason::Unresolved)?;
    let krate = item.module(sema.db).krate(sema.db);
    if !krate.is_builtin(sema.db)
        || !krate
            .display_name(sema.db)
            .is_some_and(|name| name.canonical_name().as_str() == "core")
        || !matches!(item.name(sema.db).as_str(), "assert" | "debug_assert")
    {
        return Ok(Answer::Holds(false));
    }
    let Some(token) = written_predicate(&call) else {
        return Ok(Answer::Holds(false));
    };
    let matches = sema.descend_into_macros(token).into_iter().any(|expanded| {
        if expanded.text() != "is_empty" {
            return false;
        }
        let Some(method) = expanded
            .parent()
            .and_then(|name| name.parent())
            .and_then(ast::MethodCallExpr::cast)
        else {
            return false;
        };
        let Some(implementation) = sema.resolve_method_call(&method) else {
            return false;
        };
        implementation
            .module(sema.db)
            .krate(sema.db)
            .is_builtin(sema.db)
            && method
                .receiver()
                .is_some_and(|receiver| printable(sema, &receiver))
    });
    Ok(Answer::Holds(matches))
}

fn written_predicate(call: &ast::MacroCall) -> Option<SyntaxToken> {
    let tree = call.token_tree()?;
    let start = tree.syntax().first_token()?.text_range().end();
    let delimiter = tree.syntax().last_token()?;
    let last = tree
        .syntax()
        .children_with_tokens()
        .filter(|element| {
            element.text_range().end() <= delimiter.text_range().start()
                && !element
                    .as_token()
                    .is_some_and(|token| token.kind().is_trivia())
        })
        .last()?;
    let end = match last.as_token() {
        Some(token) if token.text() == "," => token.text_range().start(),
        _ => delimiter.text_range().start(),
    };
    let offset = tree.syntax().text_range().start();
    let input = tree
        .syntax()
        .text()
        .slice(TextRange::new(
            start.checked_sub(offset)?,
            end.checked_sub(offset)?,
        ))
        .to_string();
    let parsed = ast::Expr::parse(&input, Edition::Edition2024);
    if !parsed.errors().is_empty() {
        return None;
    }
    let condition = unwrap_parens(ast::Expr::cast(parsed.syntax_node())?)?;
    let condition = if let ast::Expr::PrefixExpr(prefix) = condition {
        if prefix.op_kind() != Some(ast::UnaryOp::Not) {
            return None;
        }
        unwrap_parens(prefix.expr()?)?
    } else {
        condition
    };
    let ast::Expr::MethodCallExpr(method) = condition else {
        return None;
    };
    let name = method.name_ref()?;
    if name.text() != "is_empty" || method.arg_list()?.args().next().is_some() {
        return None;
    }
    let name = name.syntax().text_range();
    let range = TextRange::new(
        name.start().checked_add(start)?,
        name.end().checked_add(start)?,
    );
    tree.syntax()
        .covering_element(range)
        .into_token()
        .filter(|token| token.text_range() == range)
}

fn unwrap_parens(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(parens) = expr {
        expr = parens.expr()?;
    }
    Some(expr)
}

fn printable(sema: &Sema<'_>, receiver: &ast::Expr) -> bool {
    let Some(info) = sema.type_of_expr(receiver) else {
        return false;
    };
    let ty = info.original.strip_references();
    if ty.is_str() || crate::collection_use::standard(sema, &ty, &["string::String"]) {
        return true;
    }
    let element = if crate::collection_use::standard(sema, &ty, &["vec::Vec"]) {
        ty.type_arguments().next()
    } else if ty.is_array() {
        ty.as_array(sema.db)
            .map(|(element, _)| element)
            .or_else(|| info.adjusted().strip_references().as_slice())
    } else {
        ty.as_slice()
    };
    let Some(element) = element else {
        return false;
    };
    if element.contains_unknown() {
        return false;
    }
    implements_printing_traits(sema, receiver, &element).unwrap_or(false)
}

fn implements_printing_traits<'db>(
    sema: &Sema<'db>,
    receiver: &ast::Expr,
    element: &Type<'db>,
) -> Option<bool> {
    let scope = sema.scope(receiver.syntax())?;
    let debug = Trait::lang(sema.db, scope.krate(), LangItem::Debug)?;
    let partial_eq = Trait::lang(sema.db, scope.krate(), LangItem::PartialEq)?;
    Some(
        element.impls_trait(sema.db, debug, &[])
            && element.impls_trait(sema.db, partial_eq, std::slice::from_ref(element)),
    )
}
