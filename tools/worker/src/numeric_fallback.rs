//! Prove an expected-type boundary before using inferred numeric types.
use crate::answer::node;
use ra_ap_hir::{AsAssocItem, BuiltinType, Function, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::{RootDatabase, defs::Definition, search::FileReferenceNode};
use ra_ap_syntax::{
    AstNode, SourceFile, ast,
    ast::{ArrayExprKind, ElseBranch, HasAttrs, HasArgList, HasGenericArgs, UnaryOp},
};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'a> = Semantics<'a, RootDatabase>;

#[derive(PartialEq, Eq)]
enum Shape {
    Integer,
    Float,
    Tuple(Vec<Self>),
    Array(Box<Self>, usize),
}

fn unused_binding(sema: &Sema<'_>, stmt: &ast::LetStmt) -> Result<ast::Expr, Reason> {
    if stmt.ty().is_some() || stmt.let_else().is_some() {
        return Err(Reason::UnknownNumericOrigin);
    }
    let pattern = stmt.pat().ok_or(Reason::NoNode)?;
    if let ast::Pat::IdentPat(binding) = pattern {
        if binding.pat().is_some() || binding.ref_token().is_some() {
            return Err(Reason::UnknownNumericOrigin);
        }
        let scope = stmt
            .syntax()
            .ancestors()
            .find_map(ast::StmtList::cast)
            .ok_or(Reason::NoNode)?;
        let statement_end = stmt.syntax().text_range().end();
        if scope.syntax().descendants().any(|node| {
            node.text_range().start() >= statement_end && ast::MacroCall::can_cast(node.kind())
        }) {
            return Err(Reason::UnknownNumericOrigin);
        }
        let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
        let mut referenced = false;
        Definition::Local(local)
            .usages(sema)
            .search(&mut |_, reference| {
                referenced = matches!(
                    reference.name,
                    FileReferenceNode::NameRef(_) | FileReferenceNode::FormatStringEntry(_, _)
                );
                referenced
            });
        if referenced {
            return Err(Reason::UnknownNumericOrigin);
        }
    } else if !matches!(pattern, ast::Pat::WildcardPat(_)) {
        return Err(Reason::UnknownNumericOrigin);
    }
    let value = stmt.initializer().ok_or(Reason::NoNode)?;
    // No use of the binding can constrain this closure through a later call.
    // Its own signature can still determine the result.
    if let ast::Expr::ClosureExpr(closure) = value {
        if closure.async_token().is_some()
            || closure
                .ret_type()
                .is_some_and(|output| !matches!(output.ty(), Some(ast::Type::InferType(_))))
        {
            return Err(Reason::UnknownNumericOrigin);
        }
        let body = closure.body().ok_or(Reason::NoNode)?;
        // A condition can return a typed value before either branch runs.
        if body.syntax().descendants().any(|node| {
            ast::ReturnExpr::can_cast(node.kind()) || ast::MacroCall::can_cast(node.kind())
        }) {
            return Err(Reason::UnknownNumericOrigin);
        }
        return Ok(body);
    }
    Ok(value)
}

fn discarded(sema: &Sema<'_>, expr: &ra_ap_syntax::SyntaxNode) -> Result<(), Reason> {
    let parent = expr.parent().ok_or(Reason::NoNode)?;
    if ast::ExprStmt::can_cast(parent.kind()) {
        return Ok(());
    }
    let stmt = ast::LetStmt::cast(parent).ok_or(Reason::UnknownNumericOrigin)?;
    if unused_binding(sema, &stmt)?.syntax() != expr {
        return Err(Reason::UnknownNumericOrigin);
    }
    Ok(())
}

fn record_value(sema: &Sema<'_>, record: &ast::RecordExpr) -> Result<ast::Expr, Reason> {
    discarded(sema, record.syntax())?;
    let path = record.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let field = crate::numeric_parameter::constructor_field(sema, &path, resolution)?;
    let list = record.record_expr_field_list().ok_or(Reason::NoNode)?;
    let mut fields = list.fields();
    let written = fields.next().ok_or(Reason::NoNode)?;
    if list.dotdot_token().is_some()
        || fields.next().is_some()
        || sema
            .resolve_record_field(&written)
            .is_none_or(|(resolved, _, _)| resolved != field)
    {
        return Err(Reason::UnknownNumericOrigin);
    }
    written.expr().ok_or(Reason::NoNode)
}

fn free_argument(sema: &Sema<'_>, call: &ast::CallExpr) -> Result<ast::Expr, Reason> {
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
        return Err(Reason::UnknownNumericOrigin);
    };
    let path = callee.path().ok_or(Reason::NoNode)?;
    if path
        .syntax()
        .descendants()
        .any(|node| ast::GenericArgList::can_cast(node.kind()))
    {
        return Err(Reason::UnknownNumericOrigin);
    }
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::Function(function)) = resolution else {
        discarded(sema, call.syntax())?;
        crate::numeric_parameter::constructor_field(sema, &path, resolution)?;
        let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
        let argument = args.next().ok_or(Reason::NoNode)?;
        if args.next().is_some() {
            return Err(Reason::UnknownNumericOrigin);
        }
        return Ok(argument);
    };
    if function.as_assoc_item(sema.db).is_some() {
        return Err(Reason::UnknownNumericOrigin);
    }
    independent_argument(sema, function, &call.arg_list().ok_or(Reason::NoNode)?)
}

/// A bare type parameter used only as a single argument does not choose a
/// numeric type. The return type and other arguments cannot constrain it.
fn independent_argument(
    sema: &Sema<'_>,
    function: Function,
    arguments: &ast::ArgList,
) -> Result<ast::Expr, Reason> {
    let db = sema.db;
    if !function.ret_type(db).is_unit() {
        return Err(Reason::UnknownNumericOrigin);
    }
    let declaration = sema.source(function).ok_or(Reason::Unresolved)?.value;
    if declaration
        .param_list()
        .ok_or(Reason::NoNode)?
        .self_param()
        .is_some_and(|receiver| receiver.ty().is_some())
    {
        return Err(Reason::UnknownNumericOrigin);
    }
    let generic = crate::numeric_parameter::unbounded(&declaration)?;
    let parameters = function.params_without_self(db);
    let [parameter] = parameters.as_slice() else {
        return Err(Reason::UnknownNumericOrigin);
    };
    let generic = sema.to_def(&generic).ok_or(Reason::Unresolved)?;
    if parameter.ty().as_type_param(db) != Some(generic) {
        return Err(Reason::UnknownNumericOrigin);
    }
    let mut arguments = arguments.args();
    let argument = arguments.next().ok_or(Reason::NoNode)?;
    if arguments.next().is_some() {
        return Err(Reason::UnknownNumericOrigin);
    }
    Ok(argument)
}

fn literal_shape(
    sema: &Sema<'_>,
    literal: ast::Literal,
    spans: &mut Vec<Span>,
) -> Result<Shape, Reason> {
    let range = literal.syntax().text_range();
    let kind = literal.kind();
    let ty = sema
        .type_of_expr(&ast::Expr::Literal(literal))
        .and_then(|info| info.original.as_builtin())
        .ok_or(Reason::UnknownType)?;
    let shape = match kind {
        ast::LiteralKind::IntNumber(number)
            if number.suffix().is_none() && ty == BuiltinType::i32() =>
        {
            Shape::Integer
        },
        ast::LiteralKind::FloatNumber(number) if number.suffix().is_none() && ty.is_f64() => {
            Shape::Float
        },
        ast::LiteralKind::IntNumber(_)
        | ast::LiteralKind::FloatNumber(_)
        | ast::LiteralKind::String(_)
        | ast::LiteralKind::ByteString(_)
        | ast::LiteralKind::CString(_)
        | ast::LiteralKind::Char(_)
        | ast::LiteralKind::Byte(_)
        | ast::LiteralKind::Bool(_) => return Err(Reason::UnknownNumericOrigin),
    };
    spans.push(Span {
        start: range.start().into(),
        end: range.end().into(),
    });
    Ok(shape)
}

fn block_tail(block: &ast::BlockExpr) -> Result<ast::Expr, Reason> {
    if block.async_token().is_some()
        || block.const_token().is_some()
        || block.gen_token().is_some()
        || block.try_block_modifier().is_some()
        || block
            .stmt_list()
            .is_none_or(|list| list.statements().next().is_some())
    {
        return Err(Reason::UnknownNumericOrigin);
    }
    block.tail_expr().ok_or(Reason::UnknownNumericOrigin)
}

/// Only closed expression trees can propagate this proof. Array elements and
/// branch outputs must agree without a suffix or another typed expression.
fn shape(sema: &Sema<'_>, expr: ast::Expr, spans: &mut Vec<Span>) -> Result<Shape, Reason> {
    if let ast::Expr::Literal(literal) = expr {
        literal_shape(sema, literal, spans)
    } else if let ast::Expr::ParenExpr(paren) = expr {
        shape(sema, paren.expr().ok_or(Reason::NoNode)?, spans)
    } else if let ast::Expr::PrefixExpr(prefix) = &expr
        && prefix.op_kind() == Some(UnaryOp::Neg)
    {
        let inner = shape(sema, prefix.expr().ok_or(Reason::NoNode)?, spans)?;
        if !matches!(inner, Shape::Integer | Shape::Float) {
            return Err(Reason::UnknownNumericOrigin);
        }
        Ok(inner)
    } else if let ast::Expr::TupleExpr(tuple) = expr {
        tuple
            .fields()
            .map(|field| shape(sema, field, spans))
            .collect::<Result<_, _>>()
            .map(Shape::Tuple)
    } else if let ast::Expr::ArrayExpr(array) = &expr
        && let ArrayExprKind::ElementList(mut elements) = array.kind()
    {
        let first = shape(
            sema,
            elements.next().ok_or(Reason::UnknownNumericOrigin)?,
            spans,
        )?;
        let mut length = 1_usize;
        for element in elements {
            if shape(sema, element, spans)? != first {
                return Err(Reason::UnknownNumericOrigin);
            }
            length = length.saturating_add(1);
        }
        Ok(Shape::Array(Box::new(first), length))
    } else if let ast::Expr::IfExpr(branches) = expr {
        let then = block_tail(&branches.then_branch().ok_or(Reason::NoNode)?)?;
        let other = match branches.else_branch().ok_or(Reason::UnknownNumericOrigin)? {
            ElseBranch::Block(block) => block_tail(&block)?,
            ElseBranch::IfExpr(elif) => ast::Expr::IfExpr(elif),
        };
        let first = shape(sema, then, spans)?;
        if shape(sema, other, spans)? != first {
            return Err(Reason::UnknownNumericOrigin);
        }
        Ok(first)
    } else if let ast::Expr::BlockExpr(block) = expr {
        shape(sema, block_tail(&block)?, spans)
    } else {
        Err(Reason::UnknownNumericOrigin)
    }
}

// Literal patterns share the scrutinee type. A suffix anywhere in that group
// or a binding used in a guard can impose a type instead of defaulting.
fn literal_match(
    sema: &Sema<'_>,
    expr: &ast::MatchExpr,
    spans: &mut Vec<Span>,
) -> Result<(), Reason> {
    let Some(ast::Expr::Literal(input)) = expr.expr() else {
        return Err(Reason::UnknownNumericOrigin);
    };
    let input_shape = literal_shape(sema, input, spans)?;
    if !matches!(input_shape, Shape::Integer | Shape::Float) {
        return Err(Reason::UnknownNumericOrigin);
    }
    let mut result = None;
    let mut wildcard = false;
    for arm in expr.match_arm_list().ok_or(Reason::NoNode)?.arms() {
        if wildcard || arm.guard().is_some() || arm.attrs().next().is_some() {
            return Err(Reason::UnknownNumericOrigin);
        }
        let pat = arm.pat().ok_or(Reason::NoNode)?;
        if let ast::Pat::LiteralPat(pattern) = pat {
            if input_shape != Shape::Integer {
                return Err(Reason::UnknownNumericOrigin);
            }
            let literal = pattern
                .syntax()
                .children()
                .find_map(ast::Literal::cast)
                .ok_or(Reason::NoNode)?;
            let ast::LiteralKind::IntNumber(number) = literal.kind() else {
                return Err(Reason::UnknownNumericOrigin);
            };
            if number.suffix().is_some()
                || pattern.syntax().text_range() != literal.syntax().text_range()
            {
                return Err(Reason::UnknownNumericOrigin);
            }
            let range = literal.syntax().text_range();
            spans.push(Span {
                start: range.start().into(),
                end: range.end().into(),
            });
        } else if matches!(pat, ast::Pat::WildcardPat(_)) {
            wildcard = true;
        } else {
            return Err(Reason::UnknownNumericOrigin);
        }
        let current = shape(sema, arm.expr().ok_or(Reason::NoNode)?, spans)?;
        if result.as_ref().is_some_and(|first| first != &current) {
            return Err(Reason::UnknownNumericOrigin);
        }
        result = Some(current);
    }
    if !wildcard {
        return Err(Reason::UnknownNumericOrigin);
    }
    Ok(())
}

/// Clippy checks the result literals even when the signature or a call
/// constrains the closure output. Retain the actual inferred primitive type.
pub fn closure_outputs(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let stmt = node::<ast::LetStmt>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Expr::ClosureExpr(closure)) = stmt.initializer() else {
        return Err(Reason::NoNode);
    };
    if stmt.ty().is_some() || closure.async_token().is_some() {
        return Err(Reason::UnknownNumericOrigin);
    }
    let mut spans = Vec::new();
    shape(sema, closure.body().ok_or(Reason::NoNode)?, &mut spans)?;
    Ok(Answer::Spans(spans))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let value = if let Some(stmt) = node::<ast::LetStmt>(source, span) {
        unused_binding(sema, &stmt)?
    } else if let Some(record) = node::<ast::RecordExpr>(source, span) {
        record_value(sema, &record)?
    } else if let Some(call) = node::<ast::CallExpr>(source, span) {
        free_argument(sema, &call)?
    } else {
        let method = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
        if method.generic_arg_list().is_some() {
            return Err(Reason::UnknownNumericOrigin);
        }
        let function = sema
            .resolve_method_call(&method)
            .ok_or(Reason::Unresolved)?;
        independent_argument(sema, function, &method.arg_list().ok_or(Reason::NoNode)?)?
    };
    let mut spans = Vec::new();
    if let ast::Expr::MacroExpr(invocation) = &value {
        return crate::numeric_vector::elements(sema, invocation);
    }
    if let ast::Expr::MatchExpr(expr) = value {
        literal_match(sema, &expr, &mut spans)?;
    } else {
        shape(sema, value, &mut spans)?;
    }
    Ok(Answer::Spans(spans))
}
