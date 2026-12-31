//! Resolve a visible pointer field and the type required by a reference transmute.
use crate::{
    extraction::Sema,
    pointers::{standard_transmute, has_lifetime},
    pointer_pairs::visible_pointer,
};
use ra_ap_hir::{Type, Mutability};
use ra_ap_syntax::ast::{self, HasGenericArgs};
use whippy_evidence::{
    Answer, Reason, WrappedPointer, PointerConversion, PointerRegions, ReferenceKind,
};

fn spelling(ty: &Type<'_>, fuel: u8) -> Option<String> {
    let next = fuel.checked_sub(1)?;
    if let Some(t) = ty.as_builtin() {
        return Some(t.name().as_str().to_owned());
    }
    if let Some(item) = ty.as_slice() {
        return Some(format!("[{}]", spelling(&item, next)?));
    }
    let (inner, kind) = ty.as_reference()?;
    Some(format!("{}{}", borrow(kind), spelling(&inner, next)?))
}
fn borrow(kind: Mutability) -> &'static str {
    match kind {
        Mutability::Shared => "&",
        Mutability::Mut => "&mut ",
    }
}
fn explicit(call: &ast::CallExpr) -> Option<String> {
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    let args = path.path()?.segment()?.generic_arg_list()?;
    let ast::GenericArg::TypeArg(arg) = args.generic_args().nth(1)? else {
        return None;
    };
    let ast::Type::RefType(reference) = arg.ty()? else {
        return None;
    };
    Some(reference.ty()?.to_string())
}
pub(crate) fn answer(sema: &Sema<'_>, call: &ast::CallExpr) -> Result<Answer, Reason> {
    let Some((argument, output)) = standard_transmute(sema, call)? else {
        return Ok(Answer::Holds(false));
    };
    let Some((to, kind)) = output.as_reference() else {
        return Ok(Answer::Holds(false));
    };
    let input = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .adjusted();
    if input.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if input.is_raw_ptr() {
        return Ok(Answer::Holds(true));
    }
    let Some((field, pointer)) = visible_pointer(sema, call, &input)? else {
        return Ok(Answer::Holds(false));
    };
    let (from, raw) = pointer.as_raw_ptr().ok_or(Reason::UnknownType)?;
    let name = field.name(sema.db);
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other pointer expressions require parenthesized projection"
    )]
    let projection = match &argument {
        ast::Expr::PathExpr(_)
        | ast::Expr::CallExpr(_)
        | ast::Expr::MethodCallExpr(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::ParenExpr(_) => format!("{argument}.{}", name.as_str()),
        _ => format!("({argument}).{}", name.as_str()),
    };
    let source = spelling(&from, 16).ok_or(Reason::UnknownType)?;
    let target = spelling(&to, 16).ok_or(Reason::UnknownType)?;
    let erased = has_lifetime(sema.db, &from, &mut 64)?;
    let conversion = match explicit(call) {
        None if from != to => PointerConversion::Cast(target.clone()),
        None if !erased => PointerConversion::Direct,
        written => {
            let pointee = written.unwrap_or_else(|| target.clone());
            if to.is_slice() || to.is_str() {
                if erased {
                    PointerConversion::WideWithRegions(pointee)
                } else {
                    PointerConversion::Cast(pointee)
                }
            } else {
                PointerConversion::Sized {
                    pointee,
                    regions: if erased {
                        PointerRegions::Erased
                    } else {
                        PointerRegions::Absent
                    },
                }
            }
        },
    };
    Ok(Answer::WrappedPointer(Box::new(WrappedPointer {
        projection,
        source: format!(
            "*{} {source}",
            match raw {
                Mutability::Shared => "const",
                Mutability::Mut => "mut",
            }
        ),
        target: format!("{}{target}", borrow(kind)),
        reference: match kind {
            Mutability::Shared => ReferenceKind::Shared,
            Mutability::Mut => ReferenceKind::Mutable,
        },
        conversion,
    })))
}
