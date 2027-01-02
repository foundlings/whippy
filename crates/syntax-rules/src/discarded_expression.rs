//! Classify the outer expression of a discarded statement once per scan.
use std::{cell::OnceCell, collections::HashSet};

use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName},
};
use crate::tail_position::unparenthesized;

pub enum Discard {
    NoEffect(TextRange),
    UnnecessaryOperation(TextRange),
}

#[derive(Default)]
pub struct Constructors(OnceCell<HashSet<String>>);

impl Constructors {
    fn contains(&self, path: &ast::Path) -> bool {
        let Some(name) = path.segment().and_then(|segment| segment.name_ref()) else {
            return false;
        };
        if !name.text().starts_with(char::is_uppercase) {
            return false;
        }
        let Some(root) = path.syntax().ancestors().last() else {
            return false;
        };
        let names = self.0.get_or_init(|| local_constructors(&root));
        names.contains(&path.syntax().text().to_string())
            && !path
                .syntax()
                .ancestors()
                .any(|node| ast::Module::can_cast(node.kind()))
    }
}

// Limit the syntax-only proof to constructors with simple fields. A local Drop
// implementation rules out the enclosing type, including each enum variant.
fn local_constructors(root: &SyntaxNode) -> HashSet<String> {
    let mut dropped = HashSet::new();
    for item in root.children().filter_map(ast::Impl::cast) {
        if let Some(ast::Type::PathType(trait_path)) = item.trait_()
            && trait_path
                .path()
                .and_then(|p| p.segment())
                .and_then(|s| s.name_ref())
                .is_some_and(|name| name.text() == "Drop")
            && let Some(ast::Type::PathType(ty)) = item.self_ty()
            && let Some(name) = ty
                .path()
                .and_then(|p| p.segment())
                .and_then(|s| s.name_ref())
        {
            dropped.insert(name.text().to_owned());
        }
    }
    let mut names = HashSet::new();
    for item in root.children() {
        if let Some(def) = ast::Struct::cast(item.clone())
            && let Some(name) = def.name()
            && !dropped.contains(name.text())
            && def.field_list().as_ref().is_some_and(simple_fields)
        {
            names.insert(name.text().to_owned());
        } else if let Some(def) = ast::Enum::cast(item)
            && let Some(name) = def.name()
            && !dropped.contains(name.text())
            && let Some(variants) = def.variant_list()
        {
            for variant in variants.variants() {
                if let Some(variant_name) = variant.name()
                    && variant.field_list().as_ref().is_some_and(simple_fields)
                {
                    names.insert(format!("{}::{}", name.text(), variant_name.text()));
                }
            }
        }
    }
    names
}

fn simple_fields(list: &ast::FieldList) -> bool {
    fn simple(ty: Option<ast::Type>) -> bool {
        let Some(ast::Type::PathType(path)) = ty else {
            return false;
        };
        path.path()
            .and_then(|p| p.as_single_name_ref())
            .is_some_and(|name| {
                matches!(
                    name.text(),
                    "bool"
                        | "char"
                        | "i8"
                        | "i16"
                        | "i32"
                        | "i64"
                        | "i128"
                        | "isize"
                        | "u8"
                        | "u16"
                        | "u32"
                        | "u64"
                        | "u128"
                        | "usize"
                        | "f32"
                        | "f64"
                        | "String"
                )
            })
    }
    match list {
        ast::FieldList::RecordFieldList(fields) => fields.fields().all(|field| simple(field.ty())),
        ast::FieldList::TupleFieldList(fields) => fields.fields().all(|field| simple(field.ty())),
    }
}

impl Discard {
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only written value wrappers can be removed"
    )]
    pub fn lower(node: &SyntaxNode, constructors: &Constructors) -> Option<Self> {
        let statement = ast::ExprStmt::cast(node.clone())?;
        statement.semicolon_token()?;
        let expr = unparenthesized(statement.expr()?)?;
        let start = expr
            .syntax()
            .children_with_tokens()
            .find(|part| !part.kind().is_trivia() && !ast::Attr::can_cast(part.kind()))?
            .text_range()
            .start();
        let range = TextRange::new(start, expr.syntax().text_range().end());
        match &expr {
            ast::Expr::ClosureExpr(_) => return Some(Self::NoEffect(range)),
            ast::Expr::CallExpr(call) => {
                let ast::Expr::PathExpr(callee) = call.expr()? else {
                    return None;
                };
                if !constructors.contains(&callee.path()?) {
                    return None;
                }
            },
            ast::Expr::RecordExpr(record) => {
                if !constructors.contains(&record.path()?)
                    && !union_literal_record(node, record)
                {
                    return None;
                }
            },
            ast::Expr::BlockExpr(block) => {
                let list = block.stmt_list()?;
                if list.statements().next().is_some()
                    || block.unsafe_token().is_some()
                    || block.async_token().is_some()
                    || block.const_token().is_some()
                    || block.label().is_some()
                {
                    return None;
                }
                list.tail_expr()?;
            },
            ast::Expr::BinExpr(binary) => {
                if !matches!(
                    binary.op_kind()?,
                    ast::BinaryOp::ArithOp(_) | ast::BinaryOp::CmpOp(_)
                ) || !matches!(binary.lhs()?, ast::Expr::Literal(_))
                {
                    return None;
                }
            },
            ast::Expr::IndexExpr(index) => {
                if !matches!(index.base()?, ast::Expr::ArrayExpr(_)) {
                    return None;
                }
            },
            ast::Expr::FieldExpr(field) => {
                if !matches!(field.expr()?, ast::Expr::TupleExpr(_)) {
                    return None;
                }
            },
            ast::Expr::Literal(_)
            | ast::Expr::TupleExpr(_)
            | ast::Expr::ArrayExpr(_)
            | ast::Expr::RefExpr(_)
            | ast::Expr::RangeExpr(_) => {},
            ast::Expr::PrefixExpr(prefix) => {
                if !matches!(
                    prefix.expr()?,
                    ast::Expr::Literal(_) | ast::Expr::RefExpr(_)
                ) {
                    return None;
                }
            },
            _ => return None,
        }
        if in_const_item(node) {
            return None;
        }
        let mut calls = false;
        for child in expr.syntax().descendants().skip(1) {
            let Some(inner) = ast::Expr::cast(child) else {
                continue;
            };
            match inner {
                ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_) => calls = true,
                ast::Expr::Literal(_)
                | ast::Expr::ParenExpr(_)
                | ast::Expr::PathExpr(_)
                | ast::Expr::ArrayExpr(_)
                | ast::Expr::TupleExpr(_)
                | ast::Expr::RefExpr(_)
                | ast::Expr::PrefixExpr(_) => {},
                _ => return None,
            }
        }
        if calls {
            Some(Self::UnnecessaryOperation(range))
        } else if matches!(expr, ast::Expr::CallExpr(_) | ast::Expr::RecordExpr(_)) {
            let literals_only = expr
                .syntax()
                .descendants()
                .skip(1)
                .filter_map(ast::Expr::cast)
                .all(|e| matches!(e, ast::Expr::Literal(_) | ast::Expr::PathExpr(_)));
            literals_only.then_some(Self::NoEffect(range))
        } else {
            expr.syntax()
                .descendants()
                .all(|node| !ast::PathExpr::can_cast(node.kind()))
                .then_some(Self::NoEffect(range))
        }
    }
}

fn in_const_item(node: &SyntaxNode) -> bool {
    for parent in node.ancestors().skip(1) {
        if ast::Fn::can_cast(parent.kind()) || ast::ClosureExpr::can_cast(parent.kind()) {
            return false;
        }
        if ast::Const::can_cast(parent.kind())
            || ast::Static::can_cast(parent.kind())
            || ast::BlockExpr::cast(parent).is_some_and(|block| block.const_token().is_some())
        {
            return true;
        }
    }
    false
}

fn union_literal_record(node: &SyntaxNode, record: &ast::RecordExpr) -> bool {
    let Some(path) = record.path() else {
        return false;
    };
    let Some(name) = path.as_single_name_ref() else {
        return false;
    };
    let Some(root) = node.ancestors().last() else {
        return false;
    };
    let mut union_fields = None;
    for item in root.children().filter_map(ast::Union::cast) {
        if item.name().is_some_and(|item_name| item_name.text() == name.text()) {
            union_fields = item.record_field_list().map(|fields| {
                fields.fields().filter_map(|field| {
                    let field_name = field.name()?.text().to_string();
                    let ast::Type::PathType(ty) = field.ty()? else { return None };
                    let primitive = ty.path()?.as_single_name_ref()?.text().to_string();
                    Some((field_name, primitive))
                }).collect::<Vec<_>>()
            });
            break;
        }
    }
    let Some(fields) = union_fields else { return false };
    if root.children().filter_map(ast::Impl::cast).any(|item| {
        item.trait_().and_then(|ty| match ty { ast::Type::PathType(path) => path.path(), _ => None })
            .and_then(|path| path.as_single_name_ref())
            .is_some_and(|trait_name| trait_name.text() == "Drop")
            && item.self_ty().is_some_and(|ty| ty.syntax().text().to_string().contains(name.text()))
    }) { return false; }
    if fields.len() < 2 || fields.iter().any(|(_, ty)| !matches!(ty.as_str(),
        "bool" | "char" | "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
        | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "f32" | "f64"
    )) { return false; }
    let Some(initialized) = record.record_expr_field_list() else { return false };
    let Some(field) = initialized.fields().next() else { return false };
    let Some(value) = field.expr() else { return false };
    let literal_value = match value {
        ast::Expr::Literal(_) => true,
        ast::Expr::PrefixExpr(prefix) => prefix.op_kind() == Some(ast::PrefixOp::Minus)
            && prefix.expr().is_some_and(|inner| matches!(inner, ast::Expr::Literal(_))),
        _ => false,
    };
    if !literal_value { return false; }
    let Some(field_name) = field.name() else { return false };
    fields.iter().any(|(candidate, _)| candidate == field_name.text())
        && !root.descendants().filter_map(ast::LetStmt::cast).any(|local| {
            local.pat().syntax().text().to_string().split(|c: char| !c.is_alphanumeric() && c != '_').any(|part| part == name.text())
        })
}
