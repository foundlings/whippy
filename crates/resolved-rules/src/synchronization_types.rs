use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_evidence::{Facts, Origin, Span, Type};

pub fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

pub fn is_builtin_type(facts: &Facts, at: TextRange, path: &str) -> bool {
    facts.type_of(span(at)).is_some_and(|ty| is_builtin(ty, path))
}

fn is_builtin(ty: &Type, path: &str) -> bool {
    match ty {
        Type::Adt { origin: Origin::Builtin, path: found, .. } => found == path,
        Type::Reference(inner) => is_builtin(inner, path),
        Type::Integer(_) | Type::Float(_) | Type::Never | Type::EmptyEnum | Type::Other | Type::Unknown => false,
    }
}

pub fn contains_builtin_type(ty: &Type, paths: &[&str]) -> bool {
    match ty {
        Type::Adt {
            origin: Origin::Builtin,
            path,
            arguments,
        } => {
            paths.contains(&path.as_str())
                || arguments.iter().any(|inner| contains_builtin_type(inner, paths))
        },
        Type::Reference(inner) => contains_builtin_type(inner, paths),
        Type::Integer(_)
        | Type::Float(_)
        | Type::Never
        | Type::EmptyEnum
        | Type::Other
        | Type::Unknown => false,
    }
}

pub fn type_of(facts: &Facts, at: TextRange) -> Option<&Type> {
    facts.type_of(span(at))
}

pub fn await_after(list: &ast::StmtList, after: ra_ap_syntax::TextSize) -> bool {
    list.syntax().descendants().filter_map(ast::AwaitExpr::cast).any(|await_expr| {
        await_expr.syntax().text_range().start() > after
            && await_expr.syntax().ancestors().take_while(|ancestor| ancestor != list.syntax()).all(|ancestor| {
                !ast::ClosureExpr::cast(ancestor.clone()).is_some_and(|closure| closure.async_token().is_some())
                    && !ast::BlockExpr::cast(ancestor).is_some_and(|block| block.async_token().is_some())
            })
    })
}
