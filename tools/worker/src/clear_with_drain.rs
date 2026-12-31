use ra_ap_hir::{ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    SourceFile, ast,
    ast::{HasArgList, RangeItem},
};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'a> = Semantics<'a, RootDatabase>;

const WITH_ARGUMENT: [&str; 3] = [
    "vec::Vec",
    "collections::vec_deque::VecDeque",
    "string::String",
];
const WITHOUT_ARGUMENT: [&str; 3] = [
    "collections::binary_heap::BinaryHeap",
    "collections::hash::map::HashMap",
    "collections::hash::set::HashSet",
];

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if call.name_ref().is_none_or(|name| name.text() != "drain") {
        return Ok(Answer::Holds(false));
    }
    let resolved = crate::definition::method(sema, &call).ok_or(Reason::Unresolved)?;
    let whippy_evidence::Definition::Method {
        owner:
            whippy_evidence::Owner::Inherent {
                origin: whippy_evidence::Origin::Builtin,
                path: method_path,
            },
        name,
    } = resolved
    else {
        return Ok(Answer::Holds(false));
    };
    if name != "drain" {
        return Ok(Answer::Holds(false));
    }
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let receiver_type = sema
        .type_of_expr(&receiver)
        .ok_or(Reason::UnknownType)?
        .original
        .strip_references();
    let Some(receiver_adt) = receiver_type.as_adt() else {
        return Ok(Answer::Holds(false));
    };
    let Some(receiver_path) =
        crate::definition::builtin_path(sema.db, ModuleDef::Adt(receiver_adt))
    else {
        return Ok(Answer::Holds(false));
    };
    if receiver_path != method_path {
        return Ok(Answer::Holds(false));
    }
    let list = call.arg_list().ok_or(Reason::NoNode)?;
    let mut args = list.args();
    let argument = args.next();
    if args.next().is_some() {
        return Ok(Answer::Holds(false));
    }
    let holds = match argument {
        Some(argument) if WITH_ARGUMENT.contains(&receiver_path.as_str()) => {
            full_range(sema, argument, &receiver)?
        },
        Some(_) => false,
        None => WITHOUT_ARGUMENT.contains(&receiver_path.as_str()),
    };
    Ok(Answer::Holds(holds))
}

fn full_range(sema: &Sema<'_>, argument: ast::Expr, receiver: &ast::Expr) -> Result<bool, Reason> {
    let Some(ast::Expr::RangeExpr(range)) = crate::vector::unparen(argument) else {
        return Ok(false);
    };
    if range.op_kind() != Some(ra_ap_syntax::ast::RangeOp::Exclusive) {
        return Ok(false);
    }
    if let Some(start) = range.start()
        && !zero_literal(start)?
    {
        return Ok(false);
    }
    if let Some(end) = range.end()
        && !matching_length_receiver(sema, end, receiver)?
    {
        return Ok(false);
    }
    Ok(true)
}

fn zero_literal(expression: ast::Expr) -> Result<bool, Reason> {
    let Some(ast::Expr::Literal(literal)) = crate::vector::unparen(expression) else {
        return Ok(false);
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return Ok(false);
    };
    let value = number.value().map_err(|_invalid| Reason::InvalidLiteral)?;
    Ok(value == 0)
}

fn matching_length_receiver(
    sema: &Sema<'_>,
    expression: ast::Expr,
    receiver: &ast::Expr,
) -> Result<bool, Reason> {
    let Some(ast::Expr::MethodCallExpr(length)) = crate::vector::unparen(expression) else {
        return Ok(false);
    };
    if length.name_ref().is_none_or(|name| name.text() != "len")
        || length
            .arg_list()
            .is_none_or(|list| list.args().next().is_some())
    {
        return Ok(false);
    }
    let Some(length_receiver) = length.receiver() else {
        return Err(Reason::NoNode);
    };
    let collection = local(sema, receiver)?;
    let end = local(sema, &length_receiver)?;
    Ok(collection.is_some() && collection == end)
}

fn local<'db>(
    sema: &Sema<'db>,
    expression: &ast::Expr,
) -> Result<Option<ra_ap_hir::Local<'db>>, Reason> {
    let Some(ast::Expr::PathExpr(path_expression)) = crate::vector::unparen(expression.clone())
    else {
        return Ok(None);
    };
    let path = path_expression.path().ok_or(Reason::NoNode)?;
    match sema.resolve_path(&path) {
        Some(PathResolution::Local(local)) => Ok(Some(local)),
        Some(_) => Ok(None),
        None => Err(Reason::Unresolved),
    }
}
