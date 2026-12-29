//! Resolve the display adapter and direct formatting context of a Debug argument.
use ra_ap_hir::{ModuleDef, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, AstToken, ast};
use whippy_evidence::{Origin, Reason};

use crate::{
    definition::{builtin_path, origin},
    macro_operand::builtin_macro,
};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub(crate) enum Display {
    OutsideDebug { os_strings: bool },
    DebugImpl,
}

impl Display {
    pub(crate) fn at(sema: &Sema<'_>, call: &ast::MacroCall) -> Result<Self, Reason> {
        if let Some(item) = call.syntax().ancestors().find_map(ast::Impl::cast)
            && item.trait_().is_some()
        {
            let implementation = sema.to_def(&item).ok_or(Reason::Unresolved)?;
            let implemented = implementation.trait_(sema.db).ok_or(Reason::Unresolved)?;
            if builtin_path(sema.db, ModuleDef::Trait(implemented)).as_deref() == Some("fmt::Debug")
            {
                return Ok(Self::DebugImpl);
            }
        }
        Ok(Self::OutsideDebug {
            os_strings: crate::written_msrv::supports(call.syntax(), (1, 87, 0))?,
        })
    }

    pub(crate) fn available(&self, sema: &Sema<'_>, ty: &Type<'_>) -> bool {
        let Self::OutsideDebug { os_strings } = self else {
            return false;
        };
        // One Deref target covers PathBuf, OsString and direct wrappers.
        ty.strip_references().autoderef(sema.db).take(2).any(|ty| {
            let Some(adt) = ty.as_adt() else {
                return false;
            };
            match builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() {
                Some("path::Path") => true,
                Some("ffi::os_str::OsStr") => *os_strings,
                _ => false,
            }
        })
    }
}

// Require a declarative dependency forwarding the actual written literal to
// format_args. A same-named local macro or a discarded token is insufficient.
pub(crate) fn forwarded_literal(
    sema: &Sema<'_>,
    call: &ast::MacroCall,
    literal: &ast::String,
) -> bool {
    let Some(item) = sema.resolve_macro_call(call) else {
        return false;
    };
    let db = sema.db;
    let krate = item.module(db).krate(db);
    if item.is_proc_macro()
        || origin(db, krate) != Origin::Dependency
        || item.name(db).as_str() != "anyhow"
        || krate
            .display_name(db)
            .is_none_or(|name| name.canonical_name().as_str() != "anyhow")
        || crate::macro_scope::visible(sema, call, item) != Some(item)
    {
        return false;
    }
    sema.descend_into_macros_exact(literal.syntax().clone())
        .into_iter()
        .any(|token| {
            token.parent_ancestors().any(|node| {
                if ast::FormatArgsExpr::can_cast(node.kind()) {
                    return true;
                }
                ast::MacroCall::cast(node)
                    .and_then(|nested| builtin_macro(sema, &nested))
                    .is_some_and(|nested| nested.name(db).as_str() == "format_args")
            })
        })
}
