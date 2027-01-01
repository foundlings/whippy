//! Resolve concrete transmutations involving a struct with unspecified field order.
use crate::{answer::node, definition::builtin_path, iterator_maps::Sema};
use ra_ap_hir::{Adt, HirDisplay, ModuleDef, Type};
use ra_ap_syntax::{AstNode, SourceFile, ast};
use whippy_evidence::{Answer, Reason, Span, UndefinedLayout};

struct PairLayout<'db> {
    ty: Type<'db>,
    unordered: bool,
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let expression = node::<ast::Expr>(source, span).ok_or(Reason::NoNode)?;
    let ast::Expr::CallExpr(call) = expression else {
        return Err(Reason::NoNode);
    };
    let Some((argument, output)) = crate::pointers::standard_transmute(sema, &call)? else {
        return Ok(Answer::UndefinedLayout(None));
    };
    let input = sema
        .type_of_expr(&argument)
        .ok_or(Reason::UnknownType)?
        .original;
    if input.contains_unknown() || output.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some((from, to)) = pair_layouts(sema, input.clone(), output.clone()) else {
        return Ok(Answer::UndefinedLayout(None));
    };
    if from.ty == to.ty || (!from.unordered && !to.unordered) {
        return Ok(Answer::UndefinedLayout(None));
    }
    let target = sema
        .scope(call.syntax())
        .ok_or(Reason::Unresolved)?
        .krate()
        .to_display_target(sema.db);
    let from_text = input.display(sema.db, target).to_string();
    let to_text = output.display(sema.db, target).to_string();
    let layout = match (from.unordered, to.unordered) {
        (true, true) => UndefinedLayout::Both {
            from: from_text,
            to: to_text,
        },
        (true, false) => UndefinedLayout::From(from_text),
        (false, true) => UndefinedLayout::Into(to_text),
        (false, false) => return Ok(Answer::UndefinedLayout(None)),
    };
    Ok(Answer::UndefinedLayout(Some(layout)))
}

fn pair_layouts<'db>(
    sema: &Sema<'db>,
    mut from: Type<'db>,
    mut to: Type<'db>,
) -> Option<(PairLayout<'db>, PairLayout<'db>)> {
    let mut remaining = 32_u8;
    loop {
        remaining = remaining.checked_sub(1)?;
        from = peel_wrappers(sema, from)?;
        to = peel_wrappers(sema, to)?;
        if from.contains_unknown()
            || to.contains_unknown()
            || from.is_raw_ptr()
            || to.is_raw_ptr()
            || boxed(sema, &from)
            || boxed(sema, &to)
        {
            return None;
        }
        match (from.as_reference(), to.as_reference()) {
            (Some((from_inner, _)), Some((to_inner, _))) => {
                from = from_inner;
                to = to_inner;
                continue;
            },
            (Some(_), _) | (_, Some(_)) => return None,
            (None, None) => break,
        }
    }
    let (Adt::Struct(from_record), Adt::Struct(to_record)) = (from.as_adt()?, to.as_adt()?) else {
        return None;
    };
    let from_fields = from.fields(sema.db);
    let to_fields = to.fields(sema.db);
    if from_fields.len() != 2
        || to_fields.len() != 2
        || from_fields.iter().any(|(_, field)| !primitive(field))
        || to_fields.iter().any(|(_, field)| !primitive(field))
    {
        return None;
    }
    let from_layout = PairLayout {
        ty: from,
        unordered: !from_record.repr(sema.db).is_some_and(|repr| repr.c()),
    };
    let to_layout = PairLayout {
        ty: to,
        unordered: !to_record.repr(sema.db).is_some_and(|repr| repr.c()),
    };
    Some((from_layout, to_layout))
}

fn peel_wrappers<'db>(sema: &Sema<'db>, mut ty: Type<'db>) -> Option<Type<'db>> {
    for _ in 0..32 {
        if ty.contains_unknown() || ty.is_raw_ptr() || boxed(sema, &ty) {
            return None;
        }
        if ty.as_reference().is_some() {
            return Some(ty);
        }
        let Adt::Struct(_) = ty.as_adt()? else {
            return None;
        };
        let fields = ty.fields(sema.db);
        if fields.len() != 1 {
            return Some(ty);
        }
        ty = fields.into_iter().next()?.1;
    }
    None
}

fn primitive(ty: &Type<'_>) -> bool {
    ty.is_int_or_uint() || ty.is_float() || ty.is_bool() || ty.is_char()
}

fn boxed(sema: &Sema<'_>, ty: &Type<'_>) -> bool {
    ty.as_adt().is_some_and(|adt| {
        builtin_path(sema.db, ModuleDef::Adt(adt)).as_deref() == Some("boxed::Box")
    })
}
