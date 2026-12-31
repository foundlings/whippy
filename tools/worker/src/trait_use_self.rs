//! Exclude trait signature slots whose declaration names the concrete receiver.
use ra_ap_hir::{ModuleDef, PathResolution, Type};
use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode, ast};
use whippy_evidence::{Answer, Reason, Span};

use crate::{
    answer::node,
    extraction::Sema,
    use_self::{compatible_lifetimes, impl_owner},
};

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let written = node::<ast::Type>(source, span).ok_or(Reason::NoNode)?;
    if let ast::Type::PathType(path) = &written
        && matches!(
            path.path().and_then(|path| sema.resolve_path(&path)),
            Some(PathResolution::TypeParam(_))
        )
    {
        return Ok(Answer::Spans(Vec::new()));
    }
    let owner = impl_owner(written.syntax()).ok_or(Reason::NoNode)?;
    let implementation = owner.self_ty().ok_or(Reason::NoNode)?;
    if owner.trait_().is_none() || !compatible_lifetimes(sema, &written, &implementation) {
        return Ok(Answer::Spans(Vec::new()));
    }
    let receiver = sema
        .resolve_type(&implementation)
        .ok_or(Reason::UnknownType)?;
    let written_type = sema.resolve_type(&written).ok_or(Reason::UnknownType)?;
    if receiver.contains_unknown() || written_type.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let applicable =
        receiver == written_type && declaration_allows(sema, written.syntax(), &receiver)?;
    Ok(Answer::Spans(
        applicable.then_some(span).into_iter().collect(),
    ))
}

fn declaration_allows(
    sema: &Sema<'_>,
    node: &SyntaxNode,
    receiver: &Type<'_>,
) -> Result<bool, Reason> {
    let declaration = node
        .ancestors()
        .find_map(ast::AssocItem::cast)
        .ok_or(Reason::NoNode)?;
    let function = match declaration {
        ast::AssocItem::TypeAlias(alias) => {
            return Ok(alias
                .ty()
                .is_some_and(|ty| ty.syntax().text_range().contains_range(node.text_range())));
        },
        ast::AssocItem::Fn(function) => function,
        ast::AssocItem::Const(_) | ast::AssocItem::MacroCall(_) => return Ok(false),
    };
    let db = sema.db;
    let function_def = sema.to_def(&function).ok_or(Reason::Unresolved)?;
    let Some(ModuleDef::Function(declared)) =
        crate::listed::declared(db, ModuleDef::Function(function_def))
    else {
        return Err(Reason::Unresolved);
    };
    let covers_node = |outer: &SyntaxNode| outer.text_range().contains_range(node.text_range());
    let output;
    let parameters;
    let ty = if function
        .ret_type()
        .is_some_and(|ret| covers_node(ret.syntax()))
    {
        output = declared.ret_type(db);
        &output
    } else {
        let Some(index) = function
            .param_list()
            .and_then(|list| list.params().position(|param| covers_node(param.syntax())))
        else {
            return Ok(false);
        };
        parameters = declared.params_without_self(db);
        parameters.get(index).ok_or(Reason::NoNode)?.ty()
    };
    if ty.contains_unknown() {
        return Err(Reason::UnknownType);
    }
    let mut explicitly_names_receiver = false;
    ty.walk(db, |part| {
        explicitly_names_receiver |= part == *receiver;
    });
    Ok(!explicitly_names_receiver)
}
