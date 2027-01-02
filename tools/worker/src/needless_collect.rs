//! Semantic guards for immediate `collect()` consumers.
use ra_ap_hir::{CaptureKind, ModuleDef, PathResolution, Semantics, Type};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, NeedlessCollect, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn standard(sema: &Sema<'_>, ty: &Type<'_>, paths: &[&str]) -> bool {
    ty.as_adt()
        .and_then(|adt| crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)))
        .is_some_and(|path| paths.contains(&path.as_str()))
}

fn collection_paths(kind: NeedlessCollect) -> &'static [&'static str] {
    match kind {
        NeedlessCollect::Length => &[
            "vec::Vec",
            "collections::vec_deque::VecDeque",
            "collections::linked_list::LinkedList",
            "collections::binary_heap::BinaryHeap",
        ],
        NeedlessCollect::Empty => &[
            "vec::Vec",
            "collections::vec_deque::VecDeque",
            "collections::linked_list::LinkedList",
            "collections::binary_heap::BinaryHeap",
            "collections::btree::map::BTreeMap",
            "collections::btree::set::BTreeSet",
            "collections::hash::map::HashMap",
            "collections::hash::set::HashSet",
        ],
        NeedlessCollect::Contains => &[
            "vec::Vec",
            "collections::vec_deque::VecDeque",
            "collections::linked_list::LinkedList",
            "collections::btree::set::BTreeSet",
            "collections::hash::set::HashSet",
        ],
        NeedlessCollect::Index => &["vec::Vec"],
        NeedlessCollect::IntoIteratorArgument => &[],
        NeedlessCollect::Indirect => &[],
    }
}

fn has_effectful_closure(sema: &Sema<'_>, iterator: &ast::Expr) -> Result<bool, Reason> {
    for node in iterator.syntax().descendants() {
        let Some(closure) = ast::ClosureExpr::cast(node) else {
            continue;
        };
        let expression = ast::Expr::ClosureExpr(closure.clone());
        let closure_type = sema
            .type_of_expr(&expression)
            .ok_or(Reason::UnknownType)?
            .original;
        let closure_type = closure_type.as_closure().ok_or(Reason::UnknownType)?;
        if closure_type
            .captured_items(sema.db)
            .iter()
            .any(|capture| capture.kind() == CaptureKind::MutableRef)
        {
            return Ok(true);
        }
        let body = closure.body().ok_or(Reason::NoNode)?;
        if body.syntax().descendants().any(|node| {
            ast::MethodCallExpr::can_cast(node.kind())
                || ast::CallExpr::can_cast(node.kind())
                || ast::RefExpr::cast(node.clone())
                    .is_some_and(|reference| reference.mut_token().is_some())
                || ast::BinExpr::cast(node).is_some_and(|binary| {
                    matches!(binary.op_kind(), Some(ast::BinaryOp::Assignment { .. }))
                })
        }) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn same_iterator_item(
    sema: &Sema<'_>,
    iterator: &ast::Expr,
    collect: &ast::MethodCallExpr,
) -> Result<bool, Reason> {
    let iterator_type = sema
        .type_of_expr(iterator)
        .ok_or(Reason::UnknownType)?
        .original;
    let collected_type = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(collect.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    if iterator_type.contains_unknown() || collected_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    if iterator_type.strip_references().as_dyn_trait().is_some() {
        return Ok(false);
    }
    let iterator_item = iterator_type
        .iterator_item(sema.db)
        .filter(|item| !item.contains_unknown())
        .ok_or(Reason::UnknownType)?;
    let collected_iterator = collected_type
        .into_iterator_iter(sema.db)
        .filter(|item| !item.contains_unknown())
        .ok_or(Reason::UnknownType)?;
    let collected_item = collected_iterator
        .iterator_item(sema.db)
        .filter(|item| !item.contains_unknown())
        .ok_or(Reason::UnknownType)?;
    Ok(iterator_item == collected_item)
}

fn standard_consumer(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> bool {
    sema.resolve_method_call(call)
        .is_some_and(|method| method.module(sema.db).krate(sema.db).is_builtin(sema.db))
}

pub fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    kind: NeedlessCollect,
) -> Result<Answer, Reason> {
    let collect = crate::answer::node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
    if !collect
        .name_ref()
        .is_some_and(|name| name.text() == "collect")
    {
        return Ok(Answer::Holds(false));
    }
    if crate::iterator_maps::method_owner(sema, &collect)?
        != Some(crate::iterator_maps::Container::Iterator)
    {
        return Ok(Answer::Holds(false));
    }
    let iterator = collect.receiver().ok_or(Reason::NoNode)?;
    if !same_iterator_item(sema, &iterator, &collect)? || has_effectful_closure(sema, &iterator)? {
        return Ok(Answer::Holds(false));
    }
    if kind == NeedlessCollect::Indirect {
        return Ok(Answer::Holds(indirect(sema, &collect, &iterator)?));
    }
    if kind == NeedlessCollect::IntoIteratorArgument {
        return Ok(Answer::Holds(crate::iterator_argument::accepts_argument(
            sema, &collect,
        )?));
    }
    let collected_type = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(collect.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    if !standard(sema, &collected_type, collection_paths(kind))
        && !(matches!(kind, NeedlessCollect::Empty | NeedlessCollect::Contains)
            && collected_type
                .autoderef(sema.db)
                .skip(1)
                .any(|ty| standard(sema, &ty, &["vec::Vec"])))
    {
        return Ok(Answer::Holds(false));
    }
    let parent = collect.syntax().parent().ok_or(Reason::NoNode)?;
    let matches = match kind {
        NeedlessCollect::Index => {
            let Some(index) = ast::IndexExpr::cast(parent) else {
                return Ok(Answer::Holds(false));
            };
            let index = index.index().ok_or(Reason::NoNode)?;
            sema.type_of_expr(&index)
                .ok_or(Reason::UnknownType)?
                .original
                .is_usize()
        },
        NeedlessCollect::Indirect => return Ok(Answer::Holds(false)),
        NeedlessCollect::IntoIteratorArgument => return Ok(Answer::Holds(false)),
        NeedlessCollect::Length | NeedlessCollect::Empty | NeedlessCollect::Contains => {
            let Some(call) = ast::MethodCallExpr::cast(parent) else {
                return Ok(Answer::Holds(false));
            };
            let wanted = match kind {
                NeedlessCollect::Length => "len",
                NeedlessCollect::Empty => "is_empty",
                NeedlessCollect::Contains => "contains",
                NeedlessCollect::Index
                | NeedlessCollect::IntoIteratorArgument
                | NeedlessCollect::Indirect => {
                    return Ok(Answer::Holds(false));
                },
            };
            if !call.name_ref().is_some_and(|name| name.text() == wanted)
                || !standard_consumer(sema, &call)
            {
                return Ok(Answer::Holds(false));
            }
            let output = sema
                .type_of_expr(&ast::Expr::MethodCallExpr(call.clone()))
                .ok_or(Reason::UnknownType)?
                .original;
            if kind == NeedlessCollect::Empty && !output.is_bool() {
                return Ok(Answer::Holds(false));
            }
            if kind == NeedlessCollect::Contains {
                if !output.is_bool() {
                    return Ok(Answer::Holds(false));
                }
                let argument = call
                    .arg_list()
                    .and_then(|list| list.args().next())
                    .ok_or(Reason::NoNode)?;
                let argument_type = sema
                    .type_of_expr(&argument)
                    .ok_or(Reason::UnknownType)?
                    .original;
                if !argument_type.as_reference().is_some_and(|(referent, _)| {
                    sema.type_of_expr(&iterator)
                        .and_then(|info| info.original.iterator_item(sema.db))
                        .is_some_and(|item| referent == item)
                }) {
                    return Ok(Answer::Holds(false));
                }
            }
            true
        },
    };
    Ok(Answer::Holds(matches))
}

fn indirect(
    sema: &Sema<'_>,
    collect: &ast::MethodCallExpr,
    iterator: &ast::Expr,
) -> Result<bool, Reason> {
    let Some(statement) = collect.syntax().parent().and_then(ast::LetStmt::cast) else {
        return Ok(false);
    };
    let Some(ast::Pat::IdentPat(binding)) = statement.pat() else {
        return Ok(false);
    };
    // Relocating evaluation into a loop condition or across a second
    // collection requires a shared standard iterator, not a custom iter().
    if let Some(next) = statement.syntax().next_sibling()
        && (ast::ForExpr::can_cast(next.kind())
            || ast::WhileExpr::can_cast(next.kind())
            || ast::LetStmt::can_cast(next.kind()))
    {
        let ast::Expr::MethodCallExpr(method) = iterator else {
            return Ok(false);
        };
        let base = if method.name_ref().is_some_and(|name| name.text() == "map") {
            if !standard_consumer(sema, method) {
                return Ok(false);
            }
            let Some(ast::Expr::MethodCallExpr(iter)) = method.receiver() else {
                return Ok(false);
            };
            iter
        } else {
            method.clone()
        };
        if !standard_consumer(sema, &base) {
            return Ok(false);
        }
    }
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let Some(block) = statement
        .syntax()
        .ancestors()
        .find_map(ast::BlockExpr::cast)
    else {
        return Ok(false);
    };
    let mut use_count = 0usize;
    let mut consumer = None;
    for path in block.syntax().descendants().filter_map(ast::PathExpr::cast) {
        if matches!(path.path().and_then(|path| sema.resolve_path(&path)), Some(PathResolution::Local(found)) if found == local)
        {
            use_count = use_count.checked_add(1).ok_or(Reason::UnknownType)?;
            let parent = path.syntax().parent().ok_or(Reason::NoNode)?;
            let Some(method) = ast::MethodCallExpr::cast(parent) else {
                return Ok(false);
            };
            if !method
                .receiver()
                .is_some_and(|receiver| receiver.syntax() == path.syntax())
            {
                return Ok(false);
            }
            consumer = Some(method);
        }
    }
    let Some(consumer) = consumer.filter(|_| use_count == 1) else {
        return Ok(false);
    };
    let method_name = consumer.name_ref().ok_or(Reason::NoNode)?;
    let method = method_name.text();
    if !matches!(method, "len" | "is_empty" | "contains" | "into_iter") {
        return Ok(false);
    }
    let collected = sema
        .type_of_expr(&ast::Expr::MethodCallExpr(collect.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    if !standard(sema, &collected, collection_paths(NeedlessCollect::Length)) {
        return Ok(false);
    }
    if !standard_consumer(sema, &consumer) {
        return Ok(false);
    }
    if method == "contains" {
        let Some(argument) = consumer.arg_list().and_then(|list| list.args().next()) else {
            return Ok(false);
        };
        let Some(argument_type) = sema.type_of_expr(&argument).map(|info| info.original) else {
            return Err(Reason::UnknownType);
        };
        let item = sema
            .type_of_expr(iterator)
            .and_then(|info| info.original.iterator_item(sema.db));
        if !argument_type
            .as_reference()
            .is_some_and(|(referent, _)| Some(referent) == item)
        {
            return Ok(false);
        }
    }
    Ok(true)
}
