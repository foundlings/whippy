//! Source-written integer divisions visible through the two core assertion macros.
use ra_ap_hir::{HirFileId, Semantics};
use ra_ap_hir_expand::files::InMacroFile;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode, TextRange, ast};
use whippy_evidence::{Answer, Origin, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub(crate) fn core_macro(sema: &Sema<'_>, call: &ast::MacroCall, name: &str) -> Option<bool> {
    let item = sema.resolve_macro_call(call)?;
    let krate = item.module(sema.db).krate(sema.db);
    Some(
        crate::definition::origin(sema.db, krate) == Origin::Builtin
            && krate
                .display_name(sema.db)
                .is_some_and(|display| display.canonical_name().as_str() == "core")
            && item.name(sema.db).as_str() == name,
    )
}

fn integer(sema: &Sema<'_>, expr: &ast::Expr) -> bool {
    sema.type_of_expr(expr)
        .is_some_and(|info| info.original.is_int_or_uint())
}

fn written_division(
    sema: &Sema<'_>,
    call: &ast::MacroCall,
    tree: &ast::TokenTree,
    binary: &ast::BinExpr,
) -> Option<Span> {
    if binary.op_kind() != Some(ast::BinaryOp::ArithOp(ast::ArithOp::Div)) {
        return None;
    }
    let file = sema.original_range(call.syntax()).file_id.file_id(sema.db);
    let within_arguments = |range: TextRange| tree.syntax().text_range().contains_range(range);
    let operator = binary.op_token()?;
    let HirFileId::MacroFile(expansion) = sema.hir_file_for(binary.syntax()) else {
        return None;
    };
    let (mapped, _) =
        InMacroFile::new(expansion, operator.text_range().start()).original_file_range(sema.db);
    if mapped.file_id.file_id(sema.db) != file || !within_arguments(mapped.range) {
        return None;
    }
    let original = tree.syntax().covering_element(mapped.range).into_token()?;
    if original.text_range() != mapped.range || original.text() != "/" {
        return None;
    }

    let written = |node: &SyntaxNode| {
        let mapped = sema.original_range_opt(node)?;
        (mapped.file_id.file_id(sema.db) == file
            && within_arguments(mapped.range)
            && mapped.range.contains_range(original.text_range()))
        .then_some(mapped.range)
    };
    let mut range = written(binary.syntax())?;
    for parent in binary
        .syntax()
        .ancestors()
        .skip(1)
        .take_while(|node| ast::ParenExpr::can_cast(node.kind()))
    {
        let Some(grouped) = written(&parent) else {
            break;
        };
        range = grouped;
    }
    (integer(sema, &binary.lhs()?) && integer(sema, &binary.rhs()?)).then(|| Span {
        start: range.start().into(),
        end: range.end().into(),
    })
}

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
    if !core_macro(sema, &call, "debug_assert_eq").ok_or(Reason::Unresolved)? {
        return Ok(Answer::Spans(Vec::new()));
    }
    let tree = call.token_tree().ok_or(Reason::NoNode)?;
    let expansion = sema.expand_macro_call(&call).ok_or(Reason::Unresolved)?;
    let delegate = expansion
        .value
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .find(|nested| core_macro(sema, nested, "assert_eq") == Some(true))
        .ok_or(Reason::Unresolved)?;
    let expansion = sema
        .expand_macro_call(&delegate)
        .ok_or(Reason::Unresolved)?;
    Ok(Answer::Spans(
        expansion
            .value
            .descendants()
            .filter_map(ast::BinExpr::cast)
            .filter_map(|binary| written_division(sema, &call, &tree, &binary))
            .collect(),
    ))
}
