//! Resolve standard collection peek and pop methods for manual pop-if patterns.
use crate::{answer::node, definition, iterator_maps::local_of, macro_operand::builtin_macro};
use ra_ap_hir::{AsAssocItem, AssocItemContainer, Local, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::{Answer, Definition, ManualPopIf, Origin, Owner, Reason, Span};

struct Peek<'db> {
    kind: ManualPopIf,
    local: Local<'db>,
}

enum Condition<'db> {
    Closure(Peek<'db>, ast::Expr),
    NestedIf(Peek<'db>, Local<'db>),
    LetChain(Peek<'db>, Local<'db>, ast::Expr),
}

fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr()?;
    }
    Some(expression)
}

fn no_arguments(call: &ast::MethodCallExpr) -> bool {
    call.arg_list()
        .is_some_and(|arguments| arguments.args().next().is_none())
}

fn standard_method(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MethodCallExpr,
    path: &str,
    name: &str,
) -> Result<bool, Reason> {
    let definition = definition::method(sema, call).ok_or(Reason::Unresolved)?;
    let Definition::Method { owner, name: found } = definition else {
        return Ok(false);
    };
    let Owner::Inherent {
        origin: Origin::Builtin,
        path: found_path,
    } = owner
    else {
        return Ok(false);
    };
    Ok(found_path == path && found == name)
}

fn option_method(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MethodCallExpr,
    name: &str,
) -> Result<bool, Reason> {
    standard_method(sema, call, "option::Option", name)
}

fn vec_last(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MethodCallExpr,
    receiver: &ast::Expr,
) -> Result<bool, Reason> {
    let ty = sema
        .type_of_expr(receiver)
        .ok_or(Reason::UnknownType)?
        .original;
    if !crate::collection_use::standard(sema, &ty.strip_references(), &["vec::Vec"]) {
        return Ok(false);
    }
    let method = sema.resolve_method_call(call).ok_or(Reason::Unresolved)?;
    Ok(method.module(sema.db).krate(sema.db).is_builtin(sema.db)
        && method.name(sema.db).as_str() == "last"
        && method.as_assoc_item(sema.db).is_some_and(|item| {
            matches!(item.container(sema.db), AssocItemContainer::Impl(implementation)
                if implementation.trait_(sema.db).is_none()
                    && implementation.self_ty(sema.db).is_slice())
        }))
}

fn peek<'db>(
    sema: &Semantics<'db, RootDatabase>,
    expression: ast::Expr,
) -> Result<Option<Peek<'db>>, Reason> {
    let Some(ast::Expr::MethodCallExpr(call)) = ungroup(expression) else {
        return Ok(None);
    };
    let name = call.name_ref().ok_or(Reason::NoNode)?;
    let (kind, owner, method) = match name.text() {
        "last" => (ManualPopIf::Vec, "vec::Vec", "last"),
        "back" => (
            ManualPopIf::VecDequeBack,
            "collections::vec_deque::VecDeque",
            "back",
        ),
        "front" => (
            ManualPopIf::VecDequeFront,
            "collections::vec_deque::VecDeque",
            "front",
        ),
        "peek" => (
            ManualPopIf::BinaryHeap,
            "collections::binary_heap::BinaryHeap",
            "peek",
        ),
        _ => return Ok(None),
    };
    let receiver = call.receiver().ok_or(Reason::NoNode)?;
    let standard = match kind {
        ManualPopIf::Vec => vec_last(sema, &call, &receiver)?,
        ManualPopIf::VecDequeBack | ManualPopIf::VecDequeFront | ManualPopIf::BinaryHeap => {
            standard_method(sema, &call, owner, method)?
        },
    };
    if !no_arguments(&call) || !standard {
        return Ok(None);
    }
    let Some(local) = local_of(sema, &receiver)? else {
        return Ok(None);
    };
    Ok(Some(Peek { kind, local }))
}

fn binding<'db>(
    sema: &Semantics<'db, RootDatabase>,
    pattern: ast::Pat,
) -> Result<Option<Local<'db>>, Reason> {
    let ast::Pat::TupleStructPat(tuple) = pattern else {
        return Ok(None);
    };
    let path = tuple.path().ok_or(Reason::NoNode)?;
    let resolution = sema.resolve_path(&path).ok_or(Reason::Unresolved)?;
    let PathResolution::Def(ModuleDef::EnumVariant(variant)) = resolution else {
        return Ok(None);
    };
    if variant.name(sema.db).as_str() != "Some"
        || definition::builtin_path(sema.db, ModuleDef::Adt(variant.parent_enum(sema.db).into()))
            .as_deref()
            != Some("option::Option")
    {
        return Ok(None);
    }
    let mut fields = tuple.fields();
    let Some(ast::Pat::IdentPat(binding)) = fields.next() else {
        return Ok(None);
    };
    if binding.pat().is_some() || fields.next().is_some() {
        return Ok(None);
    }
    Ok(Some(sema.to_def(&binding).ok_or(Reason::Unresolved)?))
}

fn local_used(
    sema: &Semantics<'_, RootDatabase>,
    expression: &ast::Expr,
    wanted: Local<'_>,
) -> bool {
    expression
        .syntax()
        .descendants()
        .filter_map(ast::PathExpr::cast)
        .any(|path| {
            let Some(path) = path.path() else {
                return false;
            };
            matches!(
                sema.resolve_path(&path),
                Some(PathResolution::Local(found)) if found == wanted
            )
        })
}

fn condition<'db>(
    sema: &Semantics<'db, RootDatabase>,
    expression: ast::Expr,
) -> Result<Option<Condition<'db>>, Reason> {
    let Some(expression) = ungroup(expression) else {
        return Ok(None);
    };
    if let ast::Expr::LetExpr(let_expression) = expression.clone() {
        let Some(peek) = peek(sema, let_expression.expr().ok_or(Reason::NoNode)?)? else {
            return Ok(None);
        };
        let Some(local) = binding(sema, let_expression.pat().ok_or(Reason::NoNode)?)? else {
            return Ok(None);
        };
        return Ok(Some(Condition::NestedIf(peek, local)));
    }
    if let ast::Expr::BinExpr(binary) = expression.clone()
        && binary.op_kind() == Some(ast::BinaryOp::LogicOp(ast::LogicOp::And))
    {
        let Some(ast::Expr::LetExpr(let_expression)) = binary.lhs() else {
            return Ok(None);
        };
        let Some(peek) = peek(sema, let_expression.expr().ok_or(Reason::NoNode)?)? else {
            return Ok(None);
        };
        let Some(local) = binding(sema, let_expression.pat().ok_or(Reason::NoNode)?)? else {
            return Ok(None);
        };
        let predicate = binary.rhs().ok_or(Reason::NoNode)?;
        return Ok(Some(Condition::LetChain(peek, local, predicate)));
    }
    let ast::Expr::MethodCallExpr(outer) = expression else {
        return Ok(None);
    };
    let Some(name) = outer.name_ref() else {
        return Ok(None);
    };
    if name.text() == "is_some_and" {
        if !option_method(sema, &outer, "is_some_and")? {
            return Ok(None);
        }
        let Some(ast::Expr::MethodCallExpr(inner)) = outer.receiver().and_then(ungroup) else {
            return Ok(None);
        };
        let Some(peek) = peek(sema, ast::Expr::MethodCallExpr(inner))? else {
            return Ok(None);
        };
        let mut arguments = outer.arg_list().ok_or(Reason::NoNode)?.args();
        let Some(ast::Expr::ClosureExpr(closure)) = arguments.next() else {
            return Ok(None);
        };
        if arguments.next().is_some() {
            return Ok(None);
        }
        let predicate = closure.body().ok_or(Reason::NoNode)?;
        return Ok(Some(Condition::Closure(peek, predicate)));
    }
    if name.text() != "unwrap_or" || !option_method(sema, &outer, "unwrap_or")? {
        return Ok(None);
    }
    let mut defaults = outer.arg_list().ok_or(Reason::NoNode)?.args();
    let Some(ast::Expr::Literal(default)) = defaults.next() else {
        return Ok(None);
    };
    if !matches!(default.kind(), ast::LiteralKind::Bool(false)) || defaults.next().is_some() {
        return Ok(None);
    }
    let Some(ast::Expr::MethodCallExpr(map)) = outer.receiver().and_then(ungroup) else {
        return Ok(None);
    };
    if !option_method(sema, &map, "map")? {
        return Ok(None);
    }
    let Some(receiver) = map.receiver() else {
        return Ok(None);
    };
    let Some(peek) = peek(sema, receiver)? else {
        return Ok(None);
    };
    let mut arguments = map.arg_list().ok_or(Reason::NoNode)?.args();
    let Some(ast::Expr::ClosureExpr(closure)) = arguments.next() else {
        return Ok(None);
    };
    if arguments.next().is_some() {
        return Ok(None);
    }
    let predicate = closure.body().ok_or(Reason::NoNode)?;
    let Some(result) = sema.type_of_expr(&predicate) else {
        return Ok(None);
    };
    Ok(result
        .adjusted()
        .is_bool()
        .then_some(Condition::Closure(peek, predicate)))
}

fn pop_matches(
    sema: &Semantics<'_, RootDatabase>,
    call: &ast::MethodCallExpr,
    peek: &Peek<'_>,
) -> Result<bool, Reason> {
    let Some(name) = call.name_ref() else {
        return Ok(false);
    };
    let (owner, expected_pop) = match peek.kind {
        ManualPopIf::Vec => ("vec::Vec", "pop"),
        ManualPopIf::VecDequeBack => ("collections::vec_deque::VecDeque", "pop_back"),
        ManualPopIf::VecDequeFront => ("collections::vec_deque::VecDeque", "pop_front"),
        ManualPopIf::BinaryHeap => ("collections::binary_heap::BinaryHeap", "pop"),
    };
    let expected_wrapper = match name.text() {
        "unwrap" | "unwrap_unchecked" => no_arguments(call),
        "expect" => call.arg_list().is_some_and(|args| args.args().count() == 1),
        _ => false,
    };
    if !expected_wrapper || !option_method(sema, call, name.text())? {
        return Ok(false);
    }
    let Some(receiver) = call.receiver().and_then(ungroup) else {
        return Ok(false);
    };
    let ast::Expr::MethodCallExpr(pop) = receiver else {
        return Ok(false);
    };
    Ok(pop
        .name_ref()
        .is_some_and(|pop_name| pop_name.text() == expected_pop)
        && no_arguments(&pop)
        && standard_method(sema, &pop, owner, expected_pop)?
        && same_receiver(sema, peek, &pop)?)
}

fn same_receiver(
    sema: &Semantics<'_, RootDatabase>,
    peek: &Peek<'_>,
    pop: &ast::MethodCallExpr,
) -> Result<bool, Reason> {
    let Some(receiver) = pop.receiver() else {
        return Ok(false);
    };
    Ok(local_of(sema, &receiver)?.is_some_and(|local| local == peek.local))
}

fn outside_closure(node: &SyntaxNode, root: &SyntaxNode) -> bool {
    !node
        .ancestors()
        .take_while(|ancestor| ancestor != root)
        .any(|ancestor| ast::ClosureExpr::can_cast(ancestor.kind()))
}

fn matching_pop(
    sema: &Semantics<'_, RootDatabase>,
    root: &SyntaxNode,
    peek: &Peek<'_>,
    depth: u8,
) -> Result<bool, Reason> {
    for call in root
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter(|call| {
            outside_closure(call.syntax(), root) && sema.original_range_opt(call.syntax()).is_some()
        })
    {
        if pop_matches(sema, &call, peek)? {
            return Ok(true);
        }
    }
    if depth >= 4 {
        return Ok(false);
    }
    for macro_call in root.descendants().filter_map(ast::MacroCall::cast) {
        let Some(item) = builtin_macro(sema, &macro_call) else {
            continue;
        };
        if !matches!(
            item.name(sema.db).as_str(),
            "print" | "println" | "format_args" | "format_args_nl"
        ) {
            continue;
        }
        let expansion = sema
            .expand_macro_call(&macro_call)
            .ok_or(Reason::Unresolved)?;
        if matching_pop(sema, &expansion.value, peek, depth.saturating_add(1))? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn heap_feature_enabled(source: &SourceFile) -> bool {
    source
        .syntax()
        .children()
        .filter_map(ast::Attr::cast)
        .any(|attribute| {
            attribute.excl_token().is_some()
                && attribute.as_simple_call().is_some_and(|(name, arguments)| {
                    name.as_str() == "feature"
                        && arguments.syntax().children_with_tokens().any(|element| {
                            element.into_token().is_some_and(|token| {
                                token.kind() == ra_ap_syntax::SyntaxKind::IDENT
                                    && token.text() == "binary_heap_pop_if"
                            })
                        })
                })
        })
}

pub(crate) fn of(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    let branch = node::<ast::IfExpr>(source, span).ok_or(Reason::NoNode)?;
    if branch.else_branch().is_some() {
        return Ok(Answer::ManualPopIf(None));
    }
    let Some(probe) = condition(sema, branch.condition().ok_or(Reason::NoNode)?)? else {
        return Ok(Answer::ManualPopIf(None));
    };
    let (peek, body) = match probe {
        Condition::Closure(peek, predicate) => {
            let Some(result) = sema.type_of_expr(&predicate) else {
                return Ok(Answer::ManualPopIf(None));
            };
            if !result.adjusted().is_bool() {
                return Ok(Answer::ManualPopIf(None));
            }
            (peek, branch.then_branch().ok_or(Reason::NoNode)?)
        },
        Condition::LetChain(peek, local, predicate) => {
            if !local_used(sema, &predicate, local) {
                return Ok(Answer::ManualPopIf(None));
            }
            (peek, branch.then_branch().ok_or(Reason::NoNode)?)
        },
        Condition::NestedIf(peek, local) => {
            let block = branch.then_branch().ok_or(Reason::NoNode)?;
            let Some(list) = block.stmt_list() else {
                return Ok(Answer::ManualPopIf(None));
            };
            let mut statements = list.statements();
            let expression = match (statements.next(), list.tail_expr()) {
                (None, tail) => tail,
                (Some(ast::Stmt::ExprStmt(statement)), None) if statements.next().is_none() => {
                    statement.expr()
                },
                _ => None,
            };
            let Some(ast::Expr::IfExpr(inner)) = expression else {
                return Ok(Answer::ManualPopIf(None));
            };
            if inner.else_branch().is_some()
                || !inner
                    .condition()
                    .is_some_and(|predicate| local_used(sema, &predicate, local))
            {
                return Ok(Answer::ManualPopIf(None));
            }
            (peek, inner.then_branch().ok_or(Reason::NoNode)?)
        },
    };
    let minimum = match peek.kind {
        ManualPopIf::Vec => (1, 86, 0),
        ManualPopIf::VecDequeBack | ManualPopIf::VecDequeFront => (1, 93, 0),
        ManualPopIf::BinaryHeap => (1, 0, 0),
    };
    if !crate::written_msrv::supports(branch.syntax(), minimum)?
        || (peek.kind == ManualPopIf::BinaryHeap && !heap_feature_enabled(source))
    {
        return Ok(Answer::ManualPopIf(None));
    }
    if matching_pop(sema, body.syntax(), &peek, 0)? {
        Ok(Answer::ManualPopIf(Some(peek.kind)))
    } else {
        Ok(Answer::ManualPopIf(None))
    }
}
