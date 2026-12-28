//! Per-file evidence for primitive casts. An alias can legally shadow a primitive.
use std::{cell::OnceCell, collections::HashMap};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasAttrs, HasGenericArgs, HasGenericParams, HasName},
};

#[derive(Default)]
pub struct Scopes {
    file: OnceCell<bool>,
    blocks: HashMap<TextRange, bool>,
}

#[derive(Clone, Copy)]
pub(crate) enum Target {
    Uncertain,
    Numeric,
    NamedReturn,
    DifferentParameter,
}

pub(crate) fn primitive(ty: ast::Type) -> Option<&'static str> {
    let ast::Type::PathType(path) = ty else {
        return None;
    };
    let path = path.path()?;
    if path.qualifier().is_some() || path.segment()?.generic_arg_list().is_some() {
        return None;
    }
    number(path.segment()?.name_ref()?.text())
}

fn number(text: &str) -> Option<&'static str> {
    match text {
        "i8" => Some("i8"),
        "i16" => Some("i16"),
        "i32" => Some("i32"),
        "i64" => Some("i64"),
        "i128" => Some("i128"),
        "isize" => Some("isize"),
        "u8" => Some("u8"),
        "u16" => Some("u16"),
        "u32" => Some("u32"),
        "u64" => Some("u64"),
        "u128" => Some("u128"),
        "usize" => Some("usize"),
        "f32" => Some("f32"),
        "f64" => Some("f64"),
        _ => None,
    }
}

fn may_shadow(item: &SyntaxNode) -> bool {
    if ast::MacroCall::can_cast(item.kind()) {
        return true;
    }
    if ast::Use::can_cast(item.kind()) || ast::ExternCrate::can_cast(item.kind()) {
        return item.descendants().any(|part| {
            ast::UseTree::cast(part.clone()).is_some_and(|tree| tree.star_token().is_some())
                || ast::NameRef::cast(part.clone())
                    .is_some_and(|name| number(name.text().trim_start_matches("r#")).is_some())
                || ast::Name::cast(part)
                    .is_some_and(|name| number(name.text().trim_start_matches("r#")).is_some())
        });
    }
    item.children()
        .filter_map(ast::Name::cast)
        .any(|n| number(n.text().trim_start_matches("r#")).is_some())
}

impl Scopes {
    fn unshadowed(&mut self, cast: &ast::CastExpr) -> Option<ast::Fn> {
        let mut ancestors = cast.syntax().ancestors();
        let function = ancestors.find_map(ast::Fn::cast)?;
        let root = ast::SourceFile::cast(ancestors.next()?)?;
        if function.generic_param_list().is_some()
            || !*self
                .file
                .get_or_init(|| !root.syntax().children().any(|item| may_shadow(&item)))
        {
            return None;
        }
        for block in cast
            .syntax()
            .ancestors()
            .take_while(|n| n != function.syntax())
            .filter_map(ast::StmtList::cast)
        {
            if !*self.blocks.entry(block.syntax().text_range()).or_insert_with(|| {
                !block.statements().any(|stmt| matches!(stmt, ast::Stmt::Item(_))
                   || matches!(stmt, ast::Stmt::ExprStmt(expr) if matches!(expr.expr(), Some(ast::Expr::MacroExpr(_)))))
            }) {
                return None;
            }
        }
        Some(function)
    }

    pub(crate) fn target(
        &mut self,
        cast: &ast::CastExpr,
        operand: &ast::Expr,
        name: Option<&str>,
    ) -> Target {
        let Some(name) = name else {
            return Target::Uncertain;
        };
        let Some(function) = self.unshadowed(cast) else {
            return Target::Uncertain;
        };
        if direct_parameter(cast, operand, &function).is_some_and(|ty| ty != name) {
            Target::DifferentParameter
        } else if named_return(cast, operand, &function).is_some() {
            Target::NamedReturn
        } else {
            Target::Numeric
        }
    }
}

// Restrict the proof to a direct return with no intervening bindings or closures.
fn direct_parameter(
    cast: &ast::CastExpr,
    operand: &ast::Expr,
    function: &ast::Fn,
) -> Option<&'static str> {
    let ast::Expr::PathExpr(path) = operand else {
        return None;
    };
    let name = path.path()?.as_single_name_ref()?;
    let list = function.body()?.stmt_list()?;
    if list.statements().next().is_some() || list.tail_expr()?.syntax() != cast.syntax() {
        return None;
    }
    let param = function.param_list()?.params().find(|param| {
        matches!(param.pat(), Some(ast::Pat::IdentPat(pat))
            if pat.pat().is_none() && pat.ref_token().is_none() && pat.mut_token().is_none()
                && pat.name().is_some_and(|binding| binding.text() == name.text()))
    })?;
    if param.attrs().next().is_some() {
        return None;
    }
    primitive(param.ty()?)
}

// Only accept direct returns. A trailing cast can still be sensitive to an
// earlier alias declaration or a binding introduced by another expression.
fn named_return(cast: &ast::CastExpr, operand: &ast::Expr, function: &ast::Fn) -> Option<()> {
    let ast::Expr::PathExpr(path) = operand else {
        return None;
    };
    let name = path.path()?.as_single_name_ref()?;
    let name = name.text();
    if path.syntax().text() != name {
        return None;
    }
    let matches_name = |pattern: ast::Pat| {
        matches!(pattern, ast::Pat::IdentPat(pat) if pat.pat().is_none()
            && pat.ref_token().is_none()
            && pat.name().is_some_and(|binding| binding.text() == name))
    };
    let body = function.body()?.stmt_list()?;
    let tail = body.tail_expr()?;
    if let ast::Expr::ClosureExpr(closure) = tail {
        if cast.syntax().parent()?.ne(closure.syntax()) || function.ret_type().is_none() {
            return None;
        }
        return closure
            .param_list()?
            .params()
            .any(|p| p.pat().is_some_and(matches_name))
            .then_some(());
    }
    if tail.syntax() != cast.syntax() {
        return None;
    }
    let mut statements = body.statements();
    if let Some(first) = statements.next() {
        let ast::Stmt::LetStmt(binding) = first else {
            return None;
        };
        if statements.next().is_some()
            || binding.attrs().next().is_some()
            || binding.ty().is_some()
            || !matches_name(binding.pat()?)
        {
            return None;
        }
        let ast::Expr::Literal(literal) = binding.initializer()? else {
            return None;
        };
        let suffixed = matches!(literal.kind(), ast::LiteralKind::IntNumber(n) if n.suffix().is_some())
            || matches!(literal.kind(), ast::LiteralKind::FloatNumber(n) if n.suffix().is_some());
        return suffixed.then_some(());
    }
    function
        .param_list()?
        .params()
        .any(|p| p.attrs().next().is_none() && p.pat().is_some_and(matches_name))
        .then_some(())
}

#[cfg(test)]
#[path = "tests/cast_input.rs"]
mod tests;
