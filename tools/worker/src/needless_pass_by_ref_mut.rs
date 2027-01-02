//! Check unused mutable references and shared-only Vec uses in private synchronous functions.
use ra_ap_hir::{Access, CallableKind, ModuleDef, PathResolution, Semantics};
use ra_ap_ide_db::{RootDatabase, defs::Definition as IdeDefinition};
use ra_ap_syntax::{
    AstNode, NodeOrToken, SourceFile, SyntaxKind, ast,
    ast::{HasArgList, HasVisibility, HasName},
};
use whippy_evidence::{Answer, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

fn forward_to_shared_vec(
    sema: &Sema<'_>,
    path: &ast::PathExpr,
    vec_type: &ra_ap_hir::Type<'_>,
) -> Result<bool, Reason> {
    let Some(call) = path.syntax().ancestors().find_map(ast::CallExpr::cast) else {
        return Ok(false);
    };
    let Some(arguments) = call.arg_list() else {
        return Ok(false);
    };
    let Some(index) = arguments
        .args()
        .position(|argument| argument.syntax().text_range() == path.syntax().text_range())
    else {
        return Ok(false);
    };
    let expression = call.expr().ok_or(Reason::NoNode)?;
    let callable = sema
        .resolve_expr_as_callable(&expression)
        .ok_or(Reason::Unresolved)?;
    let CallableKind::Function(function) = callable.kind() else {
        return Ok(false);
    };
    let parameters = function.assoc_fn_params(sema.db);
    let parameter = parameters.get(index).ok_or(Reason::Unresolved)?;
    let parameter_type = parameter.ty();
    Ok(parameter_type
        .as_reference_inner()
        .is_some_and(|inner| !parameter_type.is_mutable_reference() && inner.eq(vec_type)))
}

fn shared_method(sema: &Sema<'_>, path: &ast::PathExpr) -> Result<bool, Reason> {
    let Some(call) = path
        .syntax()
        .ancestors()
        .find_map(ast::MethodCallExpr::cast)
    else {
        return Ok(false);
    };
    if !call
        .receiver()
        .is_some_and(|receiver| receiver.syntax().text_range() == path.syntax().text_range())
    {
        return Ok(false);
    }
    let function = sema.resolve_method_call(&call).ok_or(Reason::Unresolved)?;
    Ok(function
        .self_param(sema.db)
        .is_some_and(|receiver| receiver.access(sema.db) == Access::Shared))
}

pub(crate) fn function_item_used(
    sema: &Sema<'_>,
    source: &SourceFile,
    function: ModuleDef,
) -> Result<bool, Reason> {
    for tree in source.syntax().descendants().filter_map(ast::UseTree::cast) {
        if tree
            .path()
            .is_some_and(|path| sema.resolve_path(&path) == Some(PathResolution::Def(function)))
        {
            return Ok(true);
        }
    }
    for path in source
        .syntax()
        .descendants()
        .filter_map(ast::PathExpr::cast)
    {
        if sema.resolve_path(&path.path().ok_or(Reason::NoNode)?)
            != Some(PathResolution::Def(function))
        {
            continue;
        }
        let direct_call = path
            .syntax()
            .parent()
            .and_then(ast::CallExpr::cast)
            .is_some_and(|call| {
                call.expr().is_some_and(|callee| {
                    callee.syntax().text_range() == path.syntax().text_range()
                })
            });
        if !direct_call {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(crate) fn function_used_outside_source(
    sema: &Sema<'_>,
    source: &SourceFile,
    function: ra_ap_hir::Function,
) -> bool {
    let current_file = sema.original_range(source.syntax()).file_id;
    IdeDefinition::Function(function)
        .usages(sema)
        .all()
        .iter()
        .any(|(file, _)| file != current_file)
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let binding = crate::answer::node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
    let parameter_type = local.ty(sema.db);
    if parameter_type.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let Some(inner_type) = parameter_type.as_reference_inner() else {
        return Ok(Answer::Holds(false));
    };
    if !parameter_type.is_mutable_reference() {
        return Ok(Answer::Holds(false));
    }
    if inner_type.is_unknown() {
        return Err(Reason::UnknownType);
    }
    let vec_type =
        crate::collection_use::standard(sema, &inner_type, &["vec::Vec"]).then_some(inner_type);
    let function = binding
        .syntax()
        .ancestors()
        .find_map(ast::Fn::cast)
        .ok_or(Reason::NoNode)?;
    if function.async_token().is_some()
        || function.unsafe_token().is_some()
        || function.visibility().is_some()
    {
        return Ok(Answer::Holds(false));
    }
    let Some(function_definition) = sema.to_def(&function) else {
        return Err(Reason::Unresolved);
    };
    if function_item_used(sema, source, ModuleDef::Function(function_definition))? {
        return Ok(Answer::Holds(false));
    }
    if function_used_outside_source(sema, source, function_definition) {
        return Ok(Answer::Holds(false));
    }
    let body = function.body().ok_or(Reason::NoNode)?;
    if body
        .syntax()
        .descendants()
        .filter_map(ast::BlockExpr::cast)
        .any(|block| block.unsafe_token().is_some())
    {
        return Ok(Answer::Holds(false));
    }
    let identifier = binding.name().ok_or(Reason::NoNode)?;
    let written = identifier.text();
    let name = written.trim_start_matches("r#");
    for token in body
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| {
            token.kind() == SyntaxKind::IDENT && token.text().trim_start_matches("r#") == name
        })
    {
        if token.text_range() == binding.syntax().text_range() {
            continue;
        }
        let Some(path) = token
            .parent()
            .and_then(|parent| parent.ancestors().find_map(ast::PathExpr::cast))
        else {
            return Err(Reason::Unresolved);
        };
        if path
            .syntax()
            .ancestors()
            .take_while(|node| node != function.syntax())
            .any(|node| {
                ast::ClosureExpr::can_cast(node.kind()) || node.kind() == SyntaxKind::TOKEN_TREE
            })
        {
            return Ok(Answer::Holds(false));
        }
        match sema.resolve_path(&path.path().ok_or(Reason::NoNode)?) {
            Some(PathResolution::Local(found)) if found == local => {
                let shared_read = if let Some(vec_type) = &vec_type {
                    shared_method(sema, &path)? || forward_to_shared_vec(sema, &path, vec_type)?
                } else {
                    false
                };
                if shared_read {
                    continue;
                }
                return Ok(Answer::Holds(false));
            },
            Some(PathResolution::Local(_)) => continue,
            Some(_) => return Err(Reason::Unresolved),
            None => return Err(Reason::Unresolved),
        }
    }
    Ok(Answer::Holds(true))
}
