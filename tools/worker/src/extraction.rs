use ra_ap_hir::{Local, ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Definition, Origin, Owner, Reason, Span};

pub type Sema<'db> = Semantics<'db, RootDatabase>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Container {
    Option,
    Result,
}

impl Container {
    pub fn for_path(path: &str) -> Option<Self> {
        match path {
            "option::Option" => Some(Self::Option),
            "result::Result" => Some(Self::Result),
            _ => None,
        }
    }
}

pub fn typed_container(sema: &Sema<'_>, ty: &Type<'_>) -> Option<Container> {
    let adt = ty.as_adt()?;
    let krate = adt.module(sema.db).krate(sema.db);
    if !krate.is_builtin(sema.db) {
        return None;
    }
    let path = ModuleDef::Adt(adt).canonical_path(sema.db, krate.edition(sema.db))?;
    Container::for_path(&path)
}

pub fn container(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<Container> {
    let Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        ..
    } = crate::definition::method(sema, call)?
    else {
        return None;
    };
    Container::for_path(&path)
}

pub fn call(source: &SourceFile, span: Span) -> Result<ast::MethodCallExpr, Reason> {
    crate::answer::node(source, span).ok_or(Reason::NoNode)
}

pub fn ungroup(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expr {
        expr = group.expr()?;
    }
    Some(expr)
}

pub fn local<'db>(sema: &Sema<'db>, expr: ast::Expr) -> Option<Local<'db>> {
    let ast::Expr::PathExpr(path) = ungroup(expr)? else {
        return None;
    };
    let PathResolution::Local(local) = sema.resolve_path(&path.path()?)? else {
        return None;
    };
    Some(local)
}
