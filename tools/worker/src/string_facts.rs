//! Standard-library identities needed by written string operations.
use ra_ap_hir::{AsAssocItem, AssocItemContainer, Function, ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span, StringFact};

use crate::{
    answer::node,
    definition::{builtin_path, builtin_trait_method},
};

type Sema<'a> = Semantics<'a, RootDatabase>;

fn builtin_type(db: &RootDatabase, ty: &Type<'_>, path: &str) -> bool {
    ty.as_adt()
        .and_then(|adt| builtin_path(db, ModuleDef::Adt(adt)))
        .is_some_and(|actual| actual == path)
}

fn string(db: &RootDatabase, ty: &Type<'_>) -> bool {
    builtin_type(db, ty, "string::String")
}

pub(crate) fn inherent_type<'db>(db: &'db RootDatabase, function: Function) -> Option<Type<'db>> {
    if !function.module(db).krate(db).is_builtin(db) {
        return None;
    }
    let AssocItemContainer::Impl(owner) = function.as_assoc_item(db)?.container(db) else {
        return None;
    };
    owner.trait_(db).is_none().then(|| owner.self_ty(db))
}

fn original<'db>(sema: &Sema<'db>, expr: &ast::Expr) -> Result<Type<'db>, Reason> {
    let ty = sema.type_of_expr(expr).ok_or(Reason::UnknownType)?.original;
    if ty.is_unknown() {
        return Err(Reason::UnknownType);
    }
    Ok(ty)
}

pub(crate) fn find_with_string_pattern(
    sema: &Sema<'_>,
    call: &ast::MethodCallExpr,
) -> Result<bool, Reason> {
    if !call.name_ref().is_some_and(|name| name.text() == "find") {
        return Ok(false);
    }
    let function = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    if !inherent_type(sema.db, function).is_some_and(|ty| ty.is_str()) {
        return Ok(false);
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let pattern = crate::iterator_maps::argument(call)?;
    let receiver = original(sema, &receiver)?.strip_references();
    let pattern = original(sema, &pattern)?.strip_references();
    Ok((receiver.is_str() || string(sema.db, &receiver))
        && (pattern.is_str() || string(sema.db, &pattern)))
}

fn method(sema: &Sema<'_>, call: &ast::MethodCallExpr, fact: StringFact) -> Result<bool, Reason> {
    let Some(function) = sema.resolve_method_call(call) else {
        return Err(Reason::Unresolved);
    };
    let db = sema.db;
    let inherent = inherent_type(db, function);
    let matches = match fact {
        StringFact::StrMethod => inherent.is_some_and(|ty| ty.is_str()),
        StringFact::StringMethod => inherent.is_some_and(|ty| string(db, &ty)),
        StringFact::StringOrStrMethod => inherent.is_some_and(|ty| ty.is_str() || string(db, &ty)),
        StringFact::ByteLength => {
            inherent.is_some_and(|ty| ty.is_slice())
                || builtin_trait_method(db, function, "iter::traits::exact_size::ExactSizeIterator")
        },
        StringFact::Extend => {
            builtin_trait_method(db, function, "iter::traits::collect::Extend")
                && string(
                    db,
                    &original(sema, &call.receiver().ok_or(Reason::NoNode)?)?.strip_references(),
                )
        },
        StringFact::ToString => builtin_trait_method(db, function, "string::ToString"),
        StringFact::IteratorMethod => {
            builtin_trait_method(db, function, "iter::traits::iterator::Iterator")
                || (function.name(db).as_str() == "next_back"
                    && builtin_trait_method(
                        db,
                        function,
                        "iter::traits::double_ended::DoubleEndedIterator",
                    ))
        },
        StringFact::RepeatMethod => {
            let receiver = call.receiver().ok_or(Reason::NoNode)?;
            let ty = original(sema, &receiver)?.strip_references();
            inherent.is_some_and(|owner| {
                (owner.is_str() && (ty.is_str() || string(db, &ty)))
                    || (owner.is_slice() && (ty.is_slice() || ty.is_array()))
            })
        },
        StringFact::SplitMethod => inherent.is_some_and(|ty| ty.is_str() || ty.is_slice()),
        StringFact::DisplayToString
        | StringFact::FromUtf8
        | StringFact::RepeatFunction
        | StringFact::OwnedString
        | StringFact::StringLike
        | StringFact::RepeatElement
        | StringFact::Byte
        | StringFact::Character => {
            return Err(Reason::NoNode);
        },
    };
    Ok(matches)
}

fn function(sema: &Sema<'_>, call: &ast::CallExpr, fact: StringFact) -> Result<bool, Reason> {
    let ast::Expr::PathExpr(path) = call.expr().ok_or(Reason::NoNode)? else {
        return Ok(false);
    };
    let Some(PathResolution::Def(ModuleDef::Function(function))) =
        sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
    else {
        return Ok(false);
    };
    let db = sema.db;
    let path = builtin_path(db, ModuleDef::Function(function));
    Ok(match fact {
        StringFact::FromUtf8 => {
            path.as_deref() == Some("str::converts::from_utf8")
                || (function.name(db).as_str() == "from_utf8"
                    && inherent_type(db, function).is_some_and(|ty| ty.is_str()))
        },
        StringFact::RepeatFunction => path.as_deref() == Some("iter::sources::repeat::repeat"),
        StringFact::StrMethod
        | StringFact::StringMethod
        | StringFact::StringOrStrMethod
        | StringFact::ByteLength
        | StringFact::Extend
        | StringFact::ToString
        | StringFact::DisplayToString
        | StringFact::IteratorMethod
        | StringFact::RepeatMethod
        | StringFact::SplitMethod
        | StringFact::OwnedString
        | StringFact::StringLike
        | StringFact::RepeatElement
        | StringFact::Byte
        | StringFact::Character => return Err(Reason::NoNode),
    })
}

pub fn answer(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    fact: StringFact,
) -> Result<Answer, Reason> {
    let result = match fact {
        StringFact::StrMethod
        | StringFact::StringMethod
        | StringFact::StringOrStrMethod
        | StringFact::ByteLength
        | StringFact::Extend
        | StringFact::ToString
        | StringFact::IteratorMethod
        | StringFact::RepeatMethod
        | StringFact::SplitMethod => {
            let call = crate::macro_operand::written_operand(sema, source, span, |expression| {
                if let ast::Expr::MethodCallExpr(call) = expression {
                    Some(call)
                } else {
                    None
                }
            })
            .ok_or(Reason::NoNode)?;
            method(sema, &call, fact)?
        },
        StringFact::DisplayToString => {
            let call = crate::macro_operand::written_operand(sema, source, span, |expression| {
                if let ast::Expr::MethodCallExpr(call) = expression {
                    Some(call)
                } else {
                    None
                }
            })
            .ok_or(Reason::NoNode)?;
            return crate::formatting_borrow::display_receiver(sema, &call)
                .map(Answer::DisplayReceiver);
        },
        StringFact::FromUtf8 | StringFact::RepeatFunction => {
            function(sema, &node(source, span).ok_or(Reason::NoNode)?, fact)?
        },
        StringFact::OwnedString
        | StringFact::StringLike
        | StringFact::RepeatElement
        | StringFact::Byte
        | StringFact::Character => {
            let expression = crate::macro_operand::written_operand(sema, source, span, Some)
                .ok_or(Reason::NoNode)?;
            let ty = original(sema, &expression)?;
            let db = sema.db;
            let base = ty.strip_references();
            match fact {
                StringFact::OwnedString => string(db, &ty),
                StringFact::StringLike => base.is_str() || string(db, &base),
                StringFact::Byte => base
                    .as_builtin()
                    .is_some_and(|ty| ty.name().as_str() == "u8"),
                StringFact::Character => {
                    ty.is_char() || ty.as_reference().is_some_and(|(inner, _)| inner.is_char())
                },
                StringFact::RepeatElement => {
                    base.is_str()
                        || string(db, &base)
                        || ((builtin_type(db, &ty, "boxed::Box")
                            || builtin_type(db, &ty, "borrow::Cow"))
                            && ty
                                .type_arguments()
                                .next()
                                .is_some_and(|inner| inner.is_str()))
                },
                StringFact::StrMethod
                | StringFact::StringMethod
                | StringFact::StringOrStrMethod
                | StringFact::ByteLength
                | StringFact::Extend
                | StringFact::ToString
                | StringFact::DisplayToString
                | StringFact::IteratorMethod
                | StringFact::RepeatMethod
                | StringFact::FromUtf8
                | StringFact::RepeatFunction
                | StringFact::SplitMethod => return Err(Reason::NoNode),
            }
        },
    };
    Ok(Answer::Holds(result))
}

pub(crate) fn ascii_comparison(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    use whippy_evidence::AsciiArgument;
    let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    let db = sema.db;
    if inherent_type(db, function).is_none() {
        return Ok(Answer::AsciiComparison(None));
    }
    let ty = original(sema, &call.receiver().ok_or(Reason::NoNode)?)?;
    let base = ty.strip_references();
    let owned = base.is_char()
        || base.as_builtin().is_some_and(|b| b.name().as_str() == "u8")
        || string(db, &base)
        || builtin_type(db, &base, "vec::Vec");
    let mode = if owned && !ty.is_reference() {
        Some(AsciiArgument::Borrow)
    } else if owned
        || base.is_str()
        || base.is_slice()
        || builtin_type(db, &base, "ffi::os_str::OsStr")
        || builtin_type(db, &base, "ffi::os_str::OsString")
    {
        Some(AsciiArgument::Direct)
    } else {
        None
    };
    Ok(Answer::AsciiComparison(mode))
}
