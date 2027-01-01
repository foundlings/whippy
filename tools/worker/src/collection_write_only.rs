use ra_ap_hir::{Local, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::ast::HasName as _;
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
    "vec::Vec",
    "collections::vec_deque::VecDeque",
    "string::String",
];

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let statement = crate::answer::node::<ast::LetStmt>(source, span).ok_or(Reason::NoNode)?;
    let Some(ast::Pat::IdentPat(binding)) = statement.pat() else {
        return Ok(Answer::Holds(false));
    };
    let name = binding.name().ok_or(Reason::NoNode)?;
    let text = name.text();
    let binding_name = text.trim_start_matches("r#");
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
    if inside_closure(block.syntax()) || hidden_use(&statement, &block, binding_name) {
        return Ok(Answer::Holds(false));
    }

    let mut saw_mutation = false;
    for path in block.syntax().descendants().filter_map(ast::PathExpr::cast) {
        let Some(written) = path.path() else {
            continue;
        };
        if !written
            .as_single_name_ref()
            .is_some_and(|name| name.text().trim_start_matches("r#") == binding_name)
        {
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
        let Some(call) = receiver_call(&path) else {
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
        if !discarded {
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

// A macro can read a binding without a path expression (format capture).
// Its input matters until a new direct binding shadows the local.
fn hidden_use(statement: &ast::LetStmt, block: &ast::BlockExpr, name: &str) -> bool {
    let Some(list) = block.stmt_list() else {
        return true;
    };
    let start = statement.syntax().text_range().start();
    for node in list
        .syntax()
        .children()
        .filter(|node| node.text_range().start() >= start)
    {
        let shadows = node != *statement.syntax()
            && ast::LetStmt::cast(node.clone()).and_then(|other| other.pat()).is_some_and(|pat| {
                matches!(pat, ast::Pat::IdentPat(ident) if ident.name().is_some_and(|n| n.text().trim_start_matches("r#") == name))
            });
        let end = if shadows {
            ast::LetStmt::cast(node.clone()).and_then(|other| other.initializer())
        } else {
            None
        };
        if shadows && end.is_none() {
            return false;
        }
        let scope = end.as_ref().map_or(&node, AstNode::syntax);
        if scope.descendants().any(|child| {
            ast::MacroCall::can_cast(child.kind())
                || ast::RecordExprField::cast(child).is_some_and(|field| {
                    field.colon_token().is_none()
                        && field
                            .expr()
                            .is_some_and(|expr| expr.syntax().text() == name)
                })
        }) {
            return true;
        }
        if shadows {
            return false;
        }
    }
    false
}

fn nested_scope(path: &ast::PathExpr, block: &SyntaxNode) -> bool {
    path.syntax()
        .ancestors()
        .take_while(|node| node != block)
        .any(|node| {
            ast::BlockExpr::can_cast(node.kind()) || ast::ClosureExpr::can_cast(node.kind())
        })
}

fn receiver_call(path: &ast::PathExpr) -> Option<ast::MethodCallExpr> {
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
    (actual == receiver).then_some(call)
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
    match type_path.as_str() {
        "collections::btree::map::BTreeMap"
        | "collections::btree::set::BTreeSet"
        | "collections::hash::map::HashMap"
        | "collections::hash::set::HashSet" => matches!(name.as_str(), "insert" | "clear"),
        "collections::binary_heap::BinaryHeap" => matches!(name.as_str(), "push" | "clear"),
        "collections::linked_list::LinkedList" => {
            matches!(name.as_str(), "push_front" | "clear")
        },
        "vec::Vec" => matches!(name.as_str(), "push" | "clear"),
        "collections::vec_deque::VecDeque" => {
            matches!(name.as_str(), "push_front" | "clear")
        },
        "string::String" => matches!(name.as_str(), "push" | "clear"),
        _ => false,
    }
}
