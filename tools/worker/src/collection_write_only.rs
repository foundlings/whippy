use ra_ap_hir::{AsAssocItem, AssocItemContainer, Local, ModuleDef, PathResolution, Semantics};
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
    "option::Option",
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
    let mutable = local.is_mut(sema.db);
    let Some(collection) = local
        .ty(sema.db)
        .as_adt()
        .and_then(|adt| crate::definition::builtin_path(sema.db, ModuleDef::Adt(adt)))
        .filter(|path| COLLECTIONS.contains(&path.as_str()))
    else {
        return Ok(Answer::Holds(false));
    };
    let literal_immutable_vec = !mutable
        && collection == "vec::Vec"
        && statement.initializer().is_some_and(|initializer| {
            let Some(ast::Expr::MacroExpr(expression)) = crate::vector::unparen(initializer) else {
                return false;
            };
            expression
                .macro_call()
                .is_some_and(|call| literal_vector(sema, &call))
        });
    if !mutable && !literal_immutable_vec {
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
    if inside_closure(block.syntax()) || hidden_use(sema, &statement, &block, binding_name) {
        return Ok(Answer::Holds(false));
    }

    let mut saw_operation = false;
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
        if collection == "vec::Vec"
            && let Some(assignment) = direct_assignment(&path)
            && assignment.op_kind() == Some(ast::BinaryOp::Assignment { op: None })
        {
            let left = assignment.lhs().and_then(direct_path);
            if left
                .as_ref()
                .is_some_and(|left| same_local(sema, left, local))
            {
                saw_operation = true;
                continue;
            }
        }
        let Some(call) = receiver_call(&path) else {
            return Ok(Answer::Holds(false));
        };
        if literal_immutable_vec {
            if !discarded_builtin_vec_query(sema, &call) {
                return Ok(Answer::Holds(false));
            }
            saw_operation = true;
            continue;
        }
        if !standard_mutation(sema, &collection, &call) {
            return Ok(Answer::Holds(false));
        }
        let discarded = call
            .syntax()
            .parent()
            .and_then(ast::ExprStmt::cast)
            .is_some()
            || (collection == "vec::Vec"
                && call.name_ref().is_some_and(|name| name.text() == "clear")
                && explicit_unit_binding(&call));
        if !discarded {
            return Ok(Answer::Holds(false));
        }
        saw_operation = true;
    }
    Ok(Answer::Holds(saw_operation))
}

fn direct_assignment(path: &ast::PathExpr) -> Option<ast::BinExpr> {
    let direct = unparenthesized(path.syntax().clone());
    direct.parent().and_then(ast::BinExpr::cast)
}

fn direct_path(expression: ast::Expr) -> Option<ast::PathExpr> {
    ast::PathExpr::cast(crate::vector::unparen(expression)?.syntax().clone())
}

fn unparenthesized(mut node: SyntaxNode) -> SyntaxNode {
    while let Some(parent) = node.parent()
        && ast::ParenExpr::can_cast(parent.kind())
    {
        node = parent;
    }
    node
}

fn same_local(sema: &Sema<'_>, path: &ast::PathExpr, local: Local<'_>) -> bool {
    let Some(path) = path.path() else {
        return false;
    };
    matches!(sema.resolve_path(&path), Some(PathResolution::Local(found)) if found == local)
}

fn inside_closure(block: &SyntaxNode) -> bool {
    block
        .ancestors()
        .skip(1)
        .any(|node| ast::ClosureExpr::can_cast(node.kind()))
}

// A literal-only standard vec! cannot capture a local. Keep nested token trees
// and identifiers opaque, including invocations shadowing the standard macro.
fn literal_vector(sema: &Sema<'_>, call: &ast::MacroCall) -> bool {
    use ra_ap_syntax::SyntaxKind;
    call.token_tree().is_some_and(|tree| {
        tree.syntax().children_with_tokens().all(|token| {
            token.kind().is_trivia()
                || matches!(
                    token.kind(),
                    SyntaxKind::L_BRACK
                        | SyntaxKind::R_BRACK
                        | SyntaxKind::INT_NUMBER
                        | SyntaxKind::COMMA
                )
        })
    }) && crate::vector::builtin_macro(sema, call)
}

// A macro can read a binding without a path expression (format capture).
// Its input matters until a new direct binding shadows the local.
fn hidden_use(
    sema: &Sema<'_>,
    statement: &ast::LetStmt,
    block: &ast::BlockExpr,
    name: &str,
) -> bool {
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
            ast::MacroCall::cast(child.clone()).is_some_and(|call| !literal_vector(sema, &call))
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

fn discarded_builtin_vec_query(sema: &Sema<'_>, call: &ast::MethodCallExpr) -> bool {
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
    path == "vec::Vec"
        && name == "is_empty"
        && call
            .syntax()
            .parent()
            .and_then(ast::ExprStmt::cast)
            .is_some()
}

fn explicit_unit_binding(call: &ast::MethodCallExpr) -> bool {
    let Some(statement) = call.syntax().parent().and_then(ast::LetStmt::cast) else {
        return false;
    };
    matches!(statement.ty(), Some(ast::Type::TupleType(tuple)) if tuple.fields().next().is_none())
}

fn standard_mutation(sema: &Sema<'_>, type_path: &str, call: &ast::MethodCallExpr) -> bool {
    let Some(method) = sema.resolve_method_call(call) else {
        return false;
    };
    let db = sema.db;
    if type_path == "vec::Vec" && method.name(db).as_str() == "reverse" {
        return method.module(db).krate(db).is_builtin(db)
            && method.as_assoc_item(db).is_some_and(|item| {
                matches!(item.container(db), AssocItemContainer::Impl(owner)
                    if owner.trait_(db).is_none() && owner.self_ty(db).is_slice())
            });
    }
    let Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    } = crate::definition::function_definition(db, method)
    else {
        return false;
    };
    if path != type_path {
        return false;
    }
    match type_path {
        "collections::btree::map::BTreeMap"
        | "collections::btree::set::BTreeSet"
        | "collections::hash::map::HashMap"
        | "collections::hash::set::HashSet" => matches!(name.as_str(), "insert" | "clear"),
        "option::Option" => name == "insert",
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

#[cfg(test)]
mod tests {
    use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

    use super::direct_assignment;

    #[test]
    fn direct_assignment_recognizes_both_self_assignment_sides() {
        let source = SourceFile::parse("fn run() { values = values; }", Edition::Edition2024);
        let paths = source
            .tree()
            .syntax()
            .descendants()
            .filter_map(ast::PathExpr::cast)
            .collect::<Vec<_>>();
        assert_eq!(paths.len(), 2);
        assert!(paths.iter().all(|path| direct_assignment(path).is_some()));
    }

    #[test]
    fn projected_assignment_target_is_not_direct() {
        let source = SourceFile::parse("fn run() { values.field = 1; }", Edition::Edition2024);
        let path = source
            .tree()
            .syntax()
            .descendants()
            .find_map(ast::PathExpr::cast);
        assert!(path.is_some_and(|path| direct_assignment(&path).is_none()));
    }

    #[test]
    fn compound_assignment_is_distinguished_from_plain_assignment() {
        let source = SourceFile::parse("fn run() { values += 1; }", Edition::Edition2024);
        let assignment = source
            .tree()
            .syntax()
            .descendants()
            .find_map(ast::PathExpr::cast)
            .and_then(|path| direct_assignment(&path));
        assert!(assignment.is_some_and(|assignment| {
            assignment.op_kind() != Some(ast::BinaryOp::Assignment { op: None })
        }));
    }
}
