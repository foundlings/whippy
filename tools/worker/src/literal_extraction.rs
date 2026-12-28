use crate::extraction::{self, Container, Sema, ungroup};
use ra_ap_hir::{ModuleDef, PathResolution};
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span};

enum Variant {
    Some,
    None,
    Ok,
    Err,
}

fn variant(sema: &Sema<'_>, receiver: ast::Expr) -> Option<Variant> {
    let receiver = ungroup(receiver)?;
    let path = if let ast::Expr::CallExpr(ctor) = receiver {
        let ast::Expr::PathExpr(path) = ungroup(ctor.expr()?)? else {
            return None;
        };
        path.path()?
    } else if let ast::Expr::PathExpr(path) = receiver {
        path.path()?
    } else {
        return None;
    };
    let PathResolution::Def(ModuleDef::EnumVariant(variant)) = sema.resolve_path(&path)? else {
        return None;
    };
    let item = variant.parent_enum(sema.db);
    let krate = item.module(sema.db).krate(sema.db);
    if !krate.is_builtin(sema.db) {
        return None;
    }
    let path = ModuleDef::Adt(item.into()).canonical_path(sema.db, krate.edition(sema.db))?;
    match (Container::for_path(&path)?, variant.name(sema.db).as_str()) {
        (Container::Option, "Some") => Some(Variant::Some),
        (Container::Option, "None") => Some(Variant::None),
        (Container::Result, "Ok") => Some(Variant::Ok),
        (Container::Result, "Err") => Some(Variant::Err),
        _ => None,
    }
}

fn check(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> Option<bool> {
    let owner = extraction::container(sema, call)?;
    let receiver = ungroup(call.receiver()?)?;
    let known = if let Some(binding) = extraction::local(sema, receiver.clone()) {
        variant(sema, crate::constant::initializer(sema, binding)?)?
    } else {
        variant(sema, receiver)?
    };
    let name = call.name_ref()?;
    Some(match (owner, known) {
        (Container::Option, Variant::Some) => matches!(
            name.text(),
            "unwrap"
                | "expect"
                | "unwrap_or"
                | "unwrap_or_default"
                | "unwrap_or_else"
                | "unwrap_unchecked"
        ),
        (Container::Option, Variant::None) => matches!(
            name.text(),
            "unwrap" | "expect" | "unwrap_or" | "unwrap_or_default" | "unwrap_or_else"
        ),
        (Container::Result, Variant::Ok) => matches!(
            name.text(),
            "unwrap"
                | "expect"
                | "unwrap_err"
                | "expect_err"
                | "unwrap_or"
                | "unwrap_or_default"
                | "unwrap_or_else"
                | "unwrap_unchecked"
        ),
        (Container::Result, Variant::Err) => matches!(
            name.text(),
            "unwrap"
                | "expect"
                | "unwrap_err"
                | "expect_err"
                | "unwrap_or"
                | "unwrap_or_default"
                | "unwrap_or_else"
                | "unwrap_err_unchecked"
        ),
        _ => false,
    })
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    Ok(Answer::Holds(
        check(sema, &extraction::call(source, span)?) == Some(true),
    ))
}
