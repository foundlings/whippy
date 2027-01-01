//! Semantic checks for written standard library file and I/O operations.
use ra_ap_hir::{
    AsAssocItem, AssocItemContainer, Function, ModuleDef, Mutability, PathResolution, ScopeDef,
    Semantics, Trait, Type,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, HasArgList},
};
use whippy_evidence::{Answer, FileIo, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    kind: FileIo,
) -> Result<Answer, Reason> {
    if kind == FileIo::UnixMode
        && let Some(call) = crate::answer::node::<ast::CallExpr>(source, span)
    {
        return Ok(Answer::Holds(from_mode(sema, &call)?));
    }
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let matches = match kind {
        FileIo::UnixMode => unix_mode(sema, &call, function)?,
        FileIo::SeekFromCurrent => seek(sema, &call, function, "Current")?,
        FileIo::SeekToStart => seek(sema, &call, function, "Start")?,
        FileIo::UnbufferedBytes => unbuffered(sema, &call, function)?,
        FileIo::Amount => ignored_amount(sema, &call, function)?,
        FileIo::MainSeparator => main_separator(sema, &call, function)?,
        FileIo::ReadLineParse => read_line_parse(sema, &call, function)?,
    };
    Ok(Answer::Holds(matches))
}

fn read_line_parse(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    function: Function,
) -> Result<bool, Reason> {
    if function.name(sema.db).as_str() != "parse" {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .adjusted()
        .strip_references();
    if !receiver_type.is_str()
        && !crate::collection_use::standard(sema, &receiver_type, &["string::String"])
    {
        return Ok(false);
    }
    let expression = ast::Expr::MethodCallExpr(call.clone());
    let parsed = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    let Some(result) = parsed.as_adt() else {
        return Ok(false);
    };
    if crate::definition::builtin_path(sema.db, ModuleDef::Adt(result)).as_deref()
        != Some("result::Result")
    {
        return Ok(false);
    }
    let Some(output) = parsed.type_arguments().next() else {
        return Err(Reason::UnknownType);
    };
    Ok(output.is_bool() || output.is_int_or_uint() || output.is_float())
}

fn main_separator(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    function: Function,
) -> Result<bool, Reason> {
    if !crate::definition::builtin_trait_method(sema.db, function, "string::ToString") {
        return Ok(false);
    }
    if call
        .arg_list()
        .and_then(|args| args.args().next())
        .is_some()
    {
        return Ok(false);
    }
    let Some(ast::Expr::PathExpr(path_expr)) = call.receiver() else {
        return Ok(false);
    };
    let Some(PathResolution::Def(ModuleDef::Const(constant))) =
        sema.resolve_path(&path_expr.path().ok_or(Reason::NoNode)?)
    else {
        return Ok(false);
    };
    if crate::definition::builtin_path(sema.db, ModuleDef::Const(constant)).as_deref()
        != Some("path::MAIN_SEPARATOR")
    {
        return Ok(false);
    }
    let Some(reference) = call.syntax().ancestors().find_map(ast::RefExpr::cast) else {
        return Ok(false);
    };
    let expression = ast::Expr::RefExpr(reference);
    let ty = sema
        .type_of_expr(&expression)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    let Some((inner, mutability)) = ty.as_reference() else {
        return Ok(false);
    };
    Ok(mutability == Mutability::Shared && inner.is_str())
}

fn associated_trait(db: &RootDatabase, function: Function) -> Option<Trait> {
    match function.as_assoc_item(db)?.container(db) {
        AssocItemContainer::Trait(trait_) => Some(trait_),
        AssocItemContainer::Impl(implementation) => implementation.trait_(db),
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum IoTrait {
    Read,
    Write,
    Seek,
    AsyncRead,
    AsyncWrite,
}

fn io_trait(db: &RootDatabase, trait_: Trait) -> Option<IoTrait> {
    match crate::definition::builtin_path(db, ModuleDef::Trait(trait_))?.as_str() {
        "io::Read" | "io::read::Read" => Some(IoTrait::Read),
        "io::Write" | "io::write::Write" => Some(IoTrait::Write),
        "io::Seek" | "io::seek::Seek" => Some(IoTrait::Seek),
        _ => None,
    }
}

pub(crate) fn is_read_method(db: &RootDatabase, function: Function) -> bool {
    associated_trait(db, function).and_then(|item| io_trait(db, item)) == Some(IoTrait::Read)
}

fn async_io_trait(db: &RootDatabase, trait_: Trait) -> Option<IoTrait> {
    let krate = trait_.module(db).krate(db);
    if krate.is_builtin(db) || krate.origin(db).is_local() {
        return None;
    }
    let crate_name = krate.display_name(db)?;
    let path = ModuleDef::Trait(trait_).canonical_path(db, krate.edition(db))?;
    match (crate_name.crate_name().as_str(), path.as_str()) {
        ("futures_util", "io::AsyncReadExt")
        | ("tokio", "io::util::async_read_ext::AsyncReadExt") => Some(IoTrait::AsyncRead),
        ("futures_util", "io::AsyncWriteExt")
        | ("tokio", "io::util::async_write_ext::AsyncWriteExt") => Some(IoTrait::AsyncWrite),
        _ => None,
    }
}

fn adt_path(db: &RootDatabase, ty: &Type<'_>) -> Option<String> {
    crate::definition::builtin_path(db, ModuleDef::Adt(ty.strip_references().as_adt()?))
}

fn from_mode(sema: &Sema<'_>, call: &ast::CallExpr) -> Result<bool, Reason> {
    let Some(ast::Expr::PathExpr(path)) = call.expr() else {
        return Ok(false);
    };
    let path = path.path().ok_or(Reason::NoNode)?;
    let Some(PathResolution::Def(ModuleDef::Function(function))) = sema.resolve_path(&path) else {
        return Ok(false);
    };
    let matches =
        crate::definition::builtin_trait_method(sema.db, function, "os::unix::fs::PermissionsExt");
    if !matches {
        return Ok(false);
    }
    let ty = sema
        .type_of_expr(&ast::Expr::CallExpr(call.clone()))
        .ok_or(Reason::UnknownType)?;
    Ok(adt_path(sema.db, &ty.original).as_deref() == Some("fs::Permissions"))
}

fn unix_mode(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    function: Function,
) -> Result<bool, Reason> {
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema.type_of_expr(&receiver).ok_or(Reason::UnknownType)?;
    let trait_path = match adt_path(sema.db, &ty.original).as_deref() {
        Some("fs::OpenOptions") => "os::unix::fs::OpenOptionsExt",
        Some("fs::DirBuilder") => "os::unix::fs::DirBuilderExt",
        Some("fs::Permissions") => "os::unix::fs::PermissionsExt",
        _ => return Ok(false),
    };
    Ok(crate::definition::builtin_trait_method(
        sema.db, function, trait_path,
    ))
}

fn unparenthesized(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

fn seek(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    function: Function,
    variant_name: &str,
) -> Result<bool, Reason> {
    if associated_trait(sema.db, function).and_then(|trait_| io_trait(sema.db, trait_))
        != Some(IoTrait::Seek)
    {
        return Ok(false);
    }
    let arg = call
        .arg_list()
        .and_then(|args| args.args().next())
        .and_then(unparenthesized);
    let Some(ast::Expr::CallExpr(constructor)) = arg else {
        return Ok(false);
    };
    let Some(ast::Expr::PathExpr(callee)) = constructor.expr() else {
        return Ok(false);
    };
    let Some(PathResolution::Def(ModuleDef::EnumVariant(variant))) =
        sema.resolve_path(&callee.path().ok_or(Reason::NoNode)?)
    else {
        return Ok(false);
    };
    Ok(variant.name(sema.db).as_str() == variant_name
        && matches!(
            crate::definition::builtin_path(
                sema.db,
                ModuleDef::Adt(variant.parent_enum(sema.db).into()),
            )
            .as_deref(),
            Some("io::SeekFrom" | "io::seek::SeekFrom"),
        ))
}

fn unbuffered(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    function: Function,
) -> Result<bool, Reason> {
    let Some(read) = associated_trait(sema.db, function) else {
        return Ok(false);
    };
    if io_trait(sema.db, read) != Some(IoTrait::Read) {
        return Ok(false);
    }
    let module = read.module(sema.db);
    let buffered = [Some(module), module.parent(sema.db)]
        .into_iter()
        .flatten()
        .find_map(|module| {
            module
                .scope(sema.db, None)
                .into_iter()
                .find_map(|(name, definition)| {
                    let ScopeDef::ModuleDef(ModuleDef::Trait(trait_)) = definition else {
                        return None;
                    };
                    (name.as_str() == "BufRead").then_some(trait_)
                })
        })
        .ok_or(Reason::Unresolved)?;
    let recv = call.receiver().ok_or(Reason::NoNode)?;
    let ty = sema
        .type_of_expr(&recv)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(!ty.impls_trait(sema.db, buffered, &[]))
}

fn ignored_amount(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
    function: Function,
) -> Result<bool, Reason> {
    let method = associated_trait(sema.db, function)
        .and_then(|trait_| io_trait(sema.db, trait_).or_else(|| async_io_trait(sema.db, trait_)));
    if !matches!(
        method,
        Some(IoTrait::Read | IoTrait::Write | IoTrait::AsyncRead | IoTrait::AsyncWrite)
    ) {
        return Ok(false);
    }
    let owner = call.syntax().ancestors().find_map(ast::Fn::cast);
    let owner_trait = match owner {
        Some(owner) => associated_trait(sema.db, sema.to_def(&owner).ok_or(Reason::Unresolved)?)
            .and_then(|trait_| {
                io_trait(sema.db, trait_).or_else(|| async_io_trait(sema.db, trait_))
            }),
        None => None,
    };
    Ok(!matches!(
        owner_trait,
        Some(IoTrait::Read | IoTrait::Write | IoTrait::AsyncRead | IoTrait::AsyncWrite)
    ))
}
