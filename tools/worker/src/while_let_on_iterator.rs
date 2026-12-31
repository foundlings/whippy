//! Verify that a direct while-let consumes a stable iterator without using it in the body.
use crate::{
    answer::node,
    definition::builtin_path,
    iterator_steps::{Sema, is_iterator_method, ungroup},
};
use ra_ap_hir::{Adjust, AssocItem, LangItem, Local, ModuleDef, Mutability, PathResolution, Trait};
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxNode, WalkEvent,
    ast::{self, HasLoopBody, LiteralKind, UnaryOp},
};
use whippy_evidence::{Reason, Span};

struct Place<'db> {
    root: Local<'db>,
    projection: Projection,
}

enum Projection {
    Fields(Vec<String>),
    Whole,
}

impl<'db> Place<'db> {
    fn of(sema: &Sema<'db>, expression: ast::Expr) -> Option<Self> {
        let expression = ungroup(expression)?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only written place projections can identify the same iterator"
        )]
        let mut place = match &expression {
            ast::Expr::PathExpr(path) => {
                let PathResolution::Local(root) = sema.resolve_path(&path.path()?)? else {
                    return None;
                };
                Some(Self {
                    root,
                    projection: Projection::Fields(Vec::new()),
                })
            },
            ast::Expr::FieldExpr(field) => {
                let mut base = Self::of(sema, field.expr()?)?;
                if let Projection::Fields(fields) = &mut base.projection {
                    fields.push(field.name_ref()?.text().to_string());
                }
                Some(base)
            },
            ast::Expr::RefExpr(reference) if reference.raw_token().is_none() => {
                Self::of(sema, reference.expr()?)
            },
            ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(UnaryOp::Deref) => {
                let inner = prefix.expr()?;
                let is_reference = sema
                    .type_of_expr(&inner)
                    .is_some_and(|ty| ty.original.is_reference());
                let mut place = Self::of(sema, inner)?;
                if !is_reference {
                    place.projection = Projection::Whole;
                }
                Some(place)
            },
            ast::Expr::IndexExpr(index) => {
                let ast::Expr::Literal(literal) = ungroup(index.index()?)? else {
                    return None;
                };
                if !matches!(literal.kind(), LiteralKind::IntNumber(_)) {
                    return None;
                }
                let mut place = Self::of(sema, index.base()?)?;
                place.projection = Projection::Whole;
                Some(place)
            },
            _ => None,
        }?;
        if sema.expr_adjustments(&expression).is_some_and(|steps| {
            steps
                .iter()
                .any(|step| matches!(step.kind, Adjust::Deref(Some(_))))
        }) {
            place.projection = Projection::Whole;
        }
        Some(place)
    }

    fn overlaps(&self, other: &Self) -> bool {
        self.root == other.root
            && match (&self.projection, &other.projection) {
                (Projection::Fields(left), Projection::Fields(right)) => {
                    left.starts_with(right) || right.starts_with(left)
                },
                (Projection::Whole, _) | (_, Projection::Whole) => true,
            }
    }
}

fn uses_iterator(sema: &Sema<'_>, body: &SyntaxNode, iterator: &Place<'_>) -> bool {
    let name = iterator.root.name(sema.db);
    let mut walk = body.preorder();
    while let Some(event) = walk.next() {
        let WalkEvent::Enter(part) = event else {
            continue;
        };
        if let Some(call) = ast::MacroCall::cast(part.clone()) {
            // Macro arguments and format captures may use the local without an AST expression.
            if call.token_tree().is_some_and(|tree| {
                tree.syntax()
                    .text()
                    .to_string()
                    .split(|ch: char| ch != '_' && !ch.is_alphanumeric())
                    .any(|word| word == name.as_str())
            }) {
                return true;
            }
            walk.skip_subtree();
            continue;
        }
        let Some(expression) = ast::Expr::cast(part) else {
            continue;
        };
        if let Some(place) = Place::of(sema, expression) {
            if iterator.overlaps(&place) {
                return true;
            }
            // Do not count the base of a proven sibling field as a separate use.
            walk.skip_subtree();
        }
    }
    false
}

fn is_option_some(sema: &Sema<'_>, pattern: &ast::TupleStructPat) -> Result<bool, Reason> {
    let path = pattern.path().ok_or(Reason::NoNode)?;
    let found = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::EnumVariant(variant)) = found else {
        return Ok(false);
    };
    Ok(variant.name(sema.db).as_str() == "Some"
        && builtin_path(sema.db, ModuleDef::Adt(variant.parent_enum(sema.db).into())).as_deref()
            == Some("option::Option"))
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<bool, Reason> {
    let expression = node::<ast::WhileExpr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::LetExpr(condition) = expression.condition().ok_or(Reason::NoNode)? else {
        return Ok(false);
    };
    let ast::Pat::TupleStructPat(pattern) = condition.pat().ok_or(Reason::NoNode)? else {
        return Ok(false);
    };
    let ast::Expr::MethodCallExpr(next) =
        ungroup(condition.expr().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?
    else {
        return Ok(false);
    };
    if !is_iterator_method(sema, &next)? || !is_option_some(sema, &pattern)? {
        return Ok(false);
    }
    for field in pattern.fields() {
        if !crate::pattern_shape::iterator_binding(sema, &field)? {
            return Ok(false);
        }
    }
    let Some(iterator) = Place::of(sema, next.receiver().ok_or(Reason::NoNode)?) else {
        return Ok(false);
    };
    let body = expression.loop_body().ok_or(Reason::NoNode)?;
    Ok(!uses_iterator(sema, body.syntax(), &iterator))
}

pub fn edit_supported(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<bool, Reason> {
    let expression = node::<ast::WhileExpr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::LetExpr(condition) = expression.condition().ok_or(Reason::NoNode)? else {
        return Ok(false);
    };
    let ast::Expr::MethodCallExpr(call) =
        ungroup(condition.expr().ok_or(Reason::NoNode)?).ok_or(Reason::NoNode)?
    else {
        return Ok(false);
    };
    let ast::Expr::PathExpr(receiver) = call.receiver().ok_or(Reason::NoNode)? else {
        return Ok(false);
    };
    let path = receiver.path().ok_or(Reason::NoNode)?;
    let name = path.as_single_name_ref().ok_or(Reason::NoNode)?;
    if !matches!(sema.resolve_path(&path), Some(PathResolution::Local(_))) {
        return Ok(false);
    }
    let ty = sema
        .type_of_expr(&ast::Expr::PathExpr(receiver.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    let receiver_ty = match (name.text() == "self", ty.as_reference()) {
        (true, Some((target, Mutability::Mut))) => target,
        (false, None) => ty,
        _ => return Ok(false),
    };
    let scope = sema.scope(receiver.syntax()).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    let sized = Trait::lang(db, scope.krate(), LangItem::Sized).ok_or(Reason::Unresolved)?;
    if receiver_ty.contains_unknown() || !receiver_ty.impls_trait(db, sized, &[]) {
        return Ok(false);
    }
    // By-ref edits must resolve to the Iterator trait rather than to an inherent method.
    let Some(iterator) = sema
        .resolve_method_call(&call)
        .and_then(|function| ra_ap_hir::AsAssocItem::as_assoc_item(function, db))
        .and_then(|item| match item.container(db) {
            ra_ap_hir::AssocItemContainer::Trait(trait_) => Some(trait_),
            ra_ap_hir::AssocItemContainer::Impl(implementation) => implementation.trait_(db),
        })
    else {
        return Err(Reason::Unresolved);
    };
    let name = iterator
        .items(db)
        .into_iter()
        .find_map(|item| match item {
            AssocItem::Function(function) if function.name(db).as_str() == "by_ref" => {
                Some(function.name(db))
            },
            _ => None,
        })
        .ok_or(Reason::Unresolved)?;
    let competing = receiver_ty
        .add_reference(db, Mutability::Mut)
        .iterate_method_candidates(db, &scope, Some(&name), |method| {
            (!crate::definition::builtin_trait_method(
                db,
                method,
                "iter::traits::iterator::Iterator",
            ))
            .then_some(())
        });
    Ok(competing.is_none())
}
