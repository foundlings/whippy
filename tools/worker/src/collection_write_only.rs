use ra_ap_hir::{Local, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode, ast};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

type Sema<'a> = Semantics<'a, RootDatabase>;

const COLLECTIONS: &[&str] = &[
    "collections::btree::map::BTreeMap",
    "collections::btree::set::BTreeSet",
    "collections::binary_heap::BinaryHeap",
    "collections::hash::map::HashMap",
    "collections::hash::set::HashSet",
    "collections::linked_list::LinkedList",
    "collections::vec::Vec",
    "collections::vec_deque::VecDeque",
    "string::String",
];

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let statement = crate::answer::node::<ast::LetStmt>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Pat::IdentPat(binding)) = statement.pat() else {
        return Ok(Answer::Holds(false));
    };
    let binding_name = binding.name().ok_or(Reason::NoNode)?.text().to_string();
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    if !local.is_mut(sema.db) || !supported_type(sema, local) {
        return Ok(Answer::Holds(false));
    }
    let Some(block) = statement
        .syntax()
        .ancestors()
        .skip(1)
        .find_map(ast::BlockExpr::cast)
    else {
        return Ok(Answer::Holds(false));
    };
    if inside_closure(block.syntax()) || contains_macro(block.syntax()) {
        return Ok(Answer::Holds(false));
    }

    let mut saw_mutation = false;
    for path in block.syntax().descendants().filter_map(ast::PathExpr::cast) {
        let Some(written) = path.path() else {
            continue;
        };
        if written.syntax().text().to_string() != binding_name {
            continue;
        }
        let Some(PathResolution::Local(found)) = sema.resolve_path(&written) else {
            return Ok(Answer::Holds(false));
        };
        if found != local {
            continue;
        }
        if nested_scope(&path, block.syntax()) {
            return Ok(Answer::Holds(false));
        }
        let Some(call) = receiver_call(sema, &path) else {
            return Ok(Answer::Holds(false));
        };
        if !standard_mutation(sema, local, &call) {
            return Ok(Answer::Holds(false));
        }
        let discarded = call
            .syntax()
            .parent()
            .and_then(ast::ExprStmt::cast)
            .is_some();
        let unit_result = sema
            .type_of_expr(&ast::Expr::MethodCallExpr(call.clone()))
            .is_some_and(|ty| ty.original.is_unit());
        if !discarded && !unit_result {
            return Ok(Answer::Holds(false));
        }
        saw_mutation = true;
    }
    Ok(Answer::Holds(saw_mutation))
}

fn supported_type(sema: &Sema<'_>, local: Local<'_>) -> bool {
    local
        .ty(sema.db)
        .as_adt()
        .and_then(|adt| crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)))
        .is_some_and(|path| COLLECTIONS.contains(&path.as_str()))
}

fn inside_closure(block: &SyntaxNode) -> bool {
    block
        .ancestors()
        .skip(1)
        .any(|node| ast::ClosureExpr::can_cast(node.kind()))
}

fn contains_macro(block: &SyntaxNode) -> bool {
    block
        .descendants()
        .any(|node| ast::MacroCall::can_cast(node.kind()))
}

fn nested_scope(path: &ast::PathExpr, block: &SyntaxNode) -> bool {
    path.syntax()
        .ancestors()
        .take_while(|node| *node != block)
        .any(|node| {
            ast::BlockExpr::can_cast(node.kind()) || ast::ClosureExpr::can_cast(node.kind())
        })
}

fn receiver_call<'a>(sema: &Sema<'a>, path: &ast::PathExpr) -> Option<ast::MethodCallExpr> {
    let mut receiver = path.syntax().clone();
    while let Some(parent) = receiver.parent()
        && ast::ParenExpr::can_cast(parent.kind())
    {
        receiver = parent;
    }
    let call = receiver.parent().and_then(ast::MethodCallExpr::cast)?;
    let actual = call.receiver()?;
    let mut actual = actual.syntax().clone();
    while let Some(parent) = actual.parent()
        && ast::ParenExpr::can_cast(parent.kind())
    {
        actual = parent;
    }
    (actual == receiver && crate::definition::method(sema, &call).is_some()).then_some(call)
}

fn standard_mutation(sema: &Sema<'_>, local: Local<'_>, call: &ast::MethodCallExpr) -> bool {
    let Some(Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    }) = crate::definition::method(sema, call)
    else {
        return false;
    };
    let Some(type_path) = local
        .ty(sema.db)
        .as_adt()
        .and_then(|adt| crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)))
    else {
        return false;
    };
    if path != type_path {
        return false;
    }
    let allowed = match type_path.as_str() {
        "collections::btree::map::BTreeMap"
        | "collections::btree::set::BTreeSet"
        | "collections::hash::map::HashMap"
        | "collections::hash::set::HashSet" => matches!(name.as_str(), "insert" | "clear"),
        "collections::binary_heap::BinaryHeap" => matches!(name.as_str(), "push" | "clear"),
        "collections::linked_list::LinkedList" => {
            matches!(name.as_str(), "push_front" | "clear")
        },
        "collections::vec::Vec" => matches!(name.as_str(), "push" | "clear"),
        "collections::vec_deque::VecDeque" => {
            matches!(name.as_str(), "push_front" | "clear")
        },
        "string::String" => matches!(name.as_str(), "push" | "clear"),
        _ => false,
    };
    allowed
}
