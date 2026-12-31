use crate::{
    definition,
    extraction::{self, Container, Sema, ungroup},
};
use ra_ap_hir::{AsAssocItem, AssocItemContainer, ModuleDef, PathResolution};
use ra_ap_syntax::{
    AstNode, AstToken, SourceFile,
    ast::{self, HasArgList, HasGenericArgs},
};
use whippy_evidence::{Answer, DefaultMethod, Definition, Origin, Owner, Reason, Span};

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

fn anchored_map(sema: &Sema<'_>, receiver: ast::Expr) -> Option<()> {
    let parent = binding_parent(sema, receiver)?;
    if let Some(param) = ast::Param::cast(parent.clone()) {
        return fully_written(&param.ty()?).then_some(());
    }
    let binding = ast::LetStmt::cast(parent)?;
    if let Some(ty) = binding.ty() {
        return fully_written(&ty).then_some(());
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other initializers cannot establish a default fallback"
    )]
    match binding.initializer()? {
        ast::Expr::CallExpr(init) => {
            let ast::Expr::PathExpr(path) = init.expr()? else {
                return None;
            };
            path_arguments(&path.path()?).then_some(())
        },
        ast::Expr::MethodCallExpr(unwrap) if unwrap.name_ref()?.text() == "unwrap" => {
            let ast::Expr::MethodCallExpr(get) = unwrap.receiver()? else {
                return None;
            };
            if get.name_ref()?.text() != "get_mut"
                || !matches!(extraction::container(sema, &unwrap)?, Container::Option)
            {
                return None;
            }
            let Definition::Method {
                owner:
                    Owner::Inherent {
                        origin: Origin::Builtin,
                        path,
                    },
                ..
            } = definition::method(sema, &get)?
            else {
                return None;
            };
            matches!(
                path.as_str(),
                "collections::hash::map::HashMap" | "collections::btree::map::BTreeMap"
            )
            .then_some(())
        },
        _ => None,
    }
}

fn entry_edit(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    arg: ast::Expr,
) -> Option<DefaultMethod> {
    let ast::Expr::MethodCallExpr(entry) = call.receiver()? else {
        return None;
    };
    if entry.name_ref()?.text() != "entry" {
        return None;
    }
    let Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        ..
    } = definition::method(sema, &entry)?
    else {
        return None;
    };
    if !matches!(
        path.as_str(),
        "collections::hash::map::HashMap" | "collections::btree::map::BTreeMap"
    ) {
        return None;
    }
    anchored_map(sema, entry.receiver()?)?;
    match (call.name_ref()?.text(), arg) {
        ("or_insert", expr) => default_value(sema, expr).map(|_| DefaultMethod::Insert),
        ("or_insert_with", ast::Expr::PathExpr(path)) => {
            default_item(sema, &path).map(|_| DefaultMethod::InsertWith)
        },
        _ => None,
    }
}

fn option_edit(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    arg: ast::Expr,
) -> Option<DefaultMethod> {
    if !matches!(extraction::container(sema, call)?, Container::Option) {
        return None;
    }
    let receiver = call.receiver()?;
    let name = call.name_ref()?;
    if let ast::Expr::BlockExpr(block) = arg {
        let body = block.stmt_list()?;
        if name.text() != "unwrap_or"
            || body.statements().next().is_some()
            || !independent_type(sema, receiver, true)
        {
            return None;
        }
        let tail = body.tail_expr()?;
        let ty = sema.type_of_expr(&tail)?.original;
        return (ty.is_int_or_uint() && matches!(default_value(sema, tail)?, DefaultValue::Trait))
            .then_some(DefaultMethod::Unwrap);
    }
    let binding = ast::LetStmt::cast(binding_parent(sema, receiver)?)?;
    let ast::Expr::CallExpr(init) = binding.initializer()? else {
        return None;
    };
    let ast::Expr::PathExpr(callee) = init.expr()? else {
        return None;
    };
    let PathResolution::Def(ModuleDef::EnumVariant(variant)) =
        sema.resolve_path(&callee.path()?)?
    else {
        return None;
    };
    if variant.name(sema.db).as_str() != "Some"
        || !variant.module(sema.db).krate(sema.db).is_builtin(sema.db)
    {
        return None;
    }
    let payload = init.arg_list()?.args().next()?;
    let ty = sema.type_of_expr(&payload)?.original;
    let adt = ty.as_adt()?;
    if definition::builtin_path(sema.db, ModuleDef::Adt(adt))? != "string::String"
        || !matches!(default_value(sema, payload)?, DefaultValue::Constructor)
    {
        return None;
    }
    match (name.text(), arg) {
        ("unwrap_or", expr) => default_value(sema, expr).map(|_| DefaultMethod::Unwrap),
        ("unwrap_or_else", ast::Expr::PathExpr(path)) => {
            default_item(sema, &path).map(|_| DefaultMethod::UnwrapElse)
        },
        _ => None,
    }
}

fn edit(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<DefaultMethod> {
    let arg = ungroup(call.arg_list()?.args().next()?)?;
    match call.name_ref()?.text() {
        "or_insert" | "or_insert_with" => entry_edit(sema, call, arg),
        "unwrap_or" | "unwrap_or_else" => option_edit(sema, call, arg),
        _ => None,
    }
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = extraction::call(source, span)?;
    let holds = match check(sema, &call) {
        Some(Container::Option) => true,
        Some(Container::Result) => crate::written_msrv::supports(call.syntax(), (1, 16, 0))?,
        None => false,
    };
    if !holds && let Some(method) = edit(sema, &call) {
        return Ok(Answer::DefaultMethod(method));
    }
    Ok(Answer::Holds(holds))
}
