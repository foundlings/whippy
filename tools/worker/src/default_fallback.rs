use crate::{
    definition,
    extraction::{self, Container, Sema, ungroup},
};
use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, PathResolution};
use ra_ap_syntax::{
    AstNode, AstToken, SourceFile,
    ast::{self, HasArgList, HasGenericArgs},
};
use whippy_evidence::{Answer, Reason, Span};

enum DefaultValue {
    Trait,
    Constructor,
}

fn default_item(sema: &Sema<'_>, path: &ast::PathExpr) -> Option<DefaultValue> {
    let PathResolution::Def(ModuleDef::Function(function)) = sema.resolve_path(&path.path()?)?
    else {
        return None;
    };
    match function.name(sema.db).as_str() {
        "default" if definition::builtin_trait_method(sema.db, function, "default::Default") => {
            Some(DefaultValue::Trait)
        },
        "new" => {
            let item = function.as_assoc_item(sema.db)?;
            let AssocItemContainer::Impl(implementation) = item.container(sema.db) else {
                return None;
            };
            if implementation.trait_(sema.db).is_some() {
                return None;
            }
            let adt = implementation.self_ty(sema.db).as_adt()?;
            let krate = adt.module(sema.db).krate(sema.db);
            if !krate.is_builtin(sema.db) {
                return None;
            }
            let path = ModuleDef::Adt(adt).canonical_path(sema.db, krate.edition(sema.db))?;
            match path.as_str() {
                "string::String" | "vec::Vec" => Some(DefaultValue::Constructor),
                _ => None,
            }
        },
        _ => None,
    }
}

fn empty_string(sema: &Sema<'_>, expr: ast::Expr) -> Option<DefaultValue> {
    let ast::Expr::MethodCallExpr(call) = ungroup(expr)? else {
        return None;
    };
    let function = sema.resolve_method_call(&call)?;
    if function.name(sema.db).as_str() != "to_string"
        || !definition::builtin_trait_method(sema.db, function, "string::ToString")
    {
        return None;
    }
    let ast::Expr::Literal(literal) = ungroup(call.receiver()?)? else {
        return None;
    };
    let ast::LiteralKind::String(value) = literal.kind() else {
        return None;
    };
    (value.syntax().text() == "\"\"").then_some(DefaultValue::Constructor)
}

fn path_arguments(path: &ast::Path) -> bool {
    path.segments()
        .filter_map(|segment| segment.generic_arg_list())
        .any(|args| {
            args.generic_args().next().is_some()
                && !args
                    .syntax()
                    .descendants()
                    .any(|node| ast::InferType::can_cast(node.kind()))
        })
}

fn constructor_anchor(sema: &Sema<'_>, expr: ast::Expr, allow_payload: bool) -> bool {
    let anchor = |path: &ast::Path| {
        path_arguments(path)
            && matches!(sema.resolve_path(path),
            Some(PathResolution::Def(ModuleDef::EnumVariant(variant)))
            if variant.module(sema.db).krate(sema.db).is_builtin(sema.db))
    };
    match ungroup(expr) {
        Some(ast::Expr::PathExpr(path)) => path.path().is_some_and(|path| anchor(&path)),
        Some(ast::Expr::CallExpr(call)) => {
            let Some(ast::Expr::PathExpr(path)) = call.expr() else {
                return false;
            };
            let Some(path) = path.path() else {
                return false;
            };
            anchor(&path)
                || allow_payload
                    && call
                        .arg_list()
                        .and_then(|list| list.args().next())
                        .is_some_and(|payload| written_payload_type(sema, payload))
                    && matches!(sema.resolve_path(&path), Some(PathResolution::Def(ModuleDef::EnumVariant(variant)))
                        if variant.module(sema.db).krate(sema.db).is_builtin(sema.db)
                        && matches!(variant.name(sema.db).as_str(), "Some" | "Ok"))
        },
        _ => false,
    }
}

fn binding_parent(sema: &Sema<'_>, expr: ast::Expr) -> Option<ra_ap_syntax::SyntaxNode> {
    let local = extraction::local(sema, expr)?;
    let source = local.primary_source(sema.db);
    source.as_ident_pat()?.syntax().parent()
}

fn fully_written(ty: &ast::Type) -> bool {
    !ty.syntax()
        .descendants()
        .any(|node| ast::InferType::can_cast(node.kind()))
}

fn written_payload_type(sema: &Sema<'_>, expr: ast::Expr) -> bool {
    let Some(expr) = ungroup(expr) else {
        return false;
    };
    if matches!(expr, ast::Expr::Literal(_)) {
        return true;
    }
    binding_parent(sema, expr).is_some_and(|parent| {
        ast::Param::cast(parent.clone())
            .and_then(|param| param.ty())
            .or_else(|| ast::LetStmt::cast(parent).and_then(|stmt| stmt.ty()))
            .is_some_and(|ty| fully_written(&ty))
    })
}

fn independent_type(sema: &Sema<'_>, expr: ast::Expr, allow_payload: bool) -> bool {
    if let Some(parent) = binding_parent(sema, expr.clone()) {
        let (annotation, init) = if let Some(stmt) = ast::LetStmt::cast(parent.clone()) {
            (stmt.ty(), stmt.initializer())
        } else if let Some(param) = ast::Param::cast(parent) {
            (param.ty(), None)
        } else {
            return false;
        };
        if let Some(ty) = annotation {
            return fully_written(&ty);
        }
        return init.is_some_and(|init| constructor_anchor(sema, init, allow_payload));
    }
    constructor_anchor(sema, expr, allow_payload)
}

fn default_value(sema: &Sema<'_>, expr: ast::Expr) -> Option<DefaultValue> {
    let ast::Expr::CallExpr(call) = ungroup(expr)? else {
        return None;
    };
    let ast::Expr::PathExpr(path) = ungroup(call.expr()?)? else {
        return None;
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    default_item(sema, &path)
}

fn check(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<Container> {
    let container = extraction::container(sema, call)?;
    let name = call.name_ref()?;
    let mut args = call.arg_list()?.args();
    let arg = ungroup(args.next()?)?;
    if args.next().is_some() {
        return None;
    }
    let value = match (container, name.text(), arg) {
        (Container::Option | Container::Result, "unwrap_or", arg) => default_value(sema, arg),
        (Container::Option, "unwrap_or_else", ast::Expr::PathExpr(path)) => {
            default_item(sema, &path)
        },
        (Container::Option, "unwrap_or_else", ast::Expr::ClosureExpr(closure)) => {
            if closure.param_list()?.params().next().is_some() {
                return None;
            }
            empty_string(sema, closure.body()?)
        },
        _ => None,
    }?;
    let receiver = call.receiver()?;
    let anchored = match value {
        DefaultValue::Trait => independent_type(sema, receiver, true),
        DefaultValue::Constructor => independent_type(sema, receiver, false),
    };
    anchored.then_some(container)
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    let holds = match check(sema, &call) {
        Some(Container::Option) => true,
        Some(Container::Result) => crate::written_msrv::supports(call.syntax(), (1, 16, 0))?,
        None => false,
    };
    Ok(Answer::Holds(holds))
}
