//! Resolve immutable indexed reads inside a written `if let` body.
use crate::{answer::node, extraction::Sema};
use ra_ap_hir::PathResolution;
use ra_ap_syntax::{AstNode, NodeOrToken, SourceFile, ast};
use whippy_evidence::{
    Answer, IndexRefutableSliceEvidence, IndexRefutableSliceUse, Reason, Span,
};

pub fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let binding = node::<ast::IdentPat>(source, span).ok_or(Reason::NoNode)?;
    if binding.mut_token().is_some() || binding.at_token().is_some() {
        return Ok(Answer::IndexRefutableSlice(None));
    }
    let name = binding
        .name()
        .ok_or(Reason::NoNode)?
        .text()
        .to_string();
    let Some(local) = sema.to_def(&binding) else {
        return Err(Reason::Unresolved);
    };
    let pattern_type = sema
        .type_of_pat(&ast::Pat::IdentPat(binding.clone()))
        .ok_or(Reason::UnknownType)?
        .original;
    let element = pattern_type
        .strip_references()
        .as_array(sema.db)
        .map(|(element, _)| element)
        .or_else(|| pattern_type.strip_references().as_slice());
    let Some(element) = element else {
        return Ok(Answer::IndexRefutableSlice(None));
    };
    let needs_ref = !(pattern_type.is_reference() && binding.ref_token().is_none())
        && !element.is_copy(sema.db);

    let Some(condition) = binding
        .syntax()
        .ancestors()
        .find_map(ast::LetExpr::cast)
    else {
        return Err(Reason::NoNode);
    };
    let Some(branch) = condition.syntax().ancestors().find_map(ast::IfExpr::cast) else {
        return Err(Reason::NoNode);
    };
    let body = branch.then_branch().ok_or(Reason::NoNode)?;
    let mut uses = Vec::new();
    for path in body.syntax().descendants().filter_map(ast::PathExpr::cast) {
        let Some(path_name) = path
            .path()
            .and_then(|path| path.as_single_name_ref())
            .map(|name| name.text().to_string())
        else {
            continue;
        };
        if path_name != name {
            continue;
        }
        let Some(PathResolution::Local(found)) = path
            .path()
            .and_then(|written| sema.resolve_path(&written))
        else {
            continue;
        };
        if found != local {
            continue;
        }
        let Some(ast::Expr::IndexExpr(index)) =
            path.syntax().parent().and_then(ast::Expr::cast)
        else {
            return Ok(Answer::IndexRefutableSlice(None));
        };
        let Some(subscript) = index.index() else {
            return Err(Reason::NoNode);
        };
        let Some(value) = literal_index(&subscript) else {
            return Ok(Answer::IndexRefutableSlice(None));
        };
        if !read_only_index(index.syntax()) {
            return Ok(Answer::IndexRefutableSlice(None));
        }
        uses.push(IndexRefutableSliceUse {
            index: value,
            range: to_span(index.syntax().text_range()),
        });
    }

    // Formatting macros retain their argument tokens instead of exposing their
    // indexed expressions in the source AST. Only compiler builtins are read.
    for call in body.syntax().descendants().filter_map(ast::MacroCall::cast) {
        let Some(tree) = call.token_tree() else {
            continue;
        };
        let tokens = tree
            .syntax()
            .descendants_with_tokens()
            .filter_map(NodeOrToken::into_token)
            .filter(|token| !token.kind().is_trivia())
            .collect::<Vec<_>>();
        let Some(item) = sema.resolve_macro_call(&call) else {
            if tokens.iter().any(|token| token.text() == name) {
                return Ok(Answer::IndexRefutableSlice(None));
            }
            continue;
        };
        let builtin_formatting = item.module(sema.db).krate(sema.db).is_builtin(sema.db)
            && matches!(
                item.name(sema.db).as_str(),
                "print" | "println" | "eprint" | "eprintln" | "format" | "format_args"
            );
        if !builtin_formatting {
            if tokens.iter().any(|token| token.text() == name) {
                return Ok(Answer::IndexRefutableSlice(None));
            }
            continue;
        }
        let mut cursor = 0;
        while cursor < tokens.len() {
            if tokens[cursor].text() != name {
                cursor += 1;
                continue;
            }
            let Some(open) = tokens.get(cursor + 1) else {
                return Ok(Answer::IndexRefutableSlice(None));
            };
            let Some(number) = tokens.get(cursor + 2) else {
                return Ok(Answer::IndexRefutableSlice(None));
            };
            let Some(close) = tokens.get(cursor + 3) else {
                return Ok(Answer::IndexRefutableSlice(None));
            };
            if open.text() != "[" || close.text() != "]" {
                return Ok(Answer::IndexRefutableSlice(None));
            }
            let Some(index_value) = number.text().parse::<u64>().ok() else {
                return Ok(Answer::IndexRefutableSlice(None));
            };
            uses.push(IndexRefutableSliceUse {
                index: index_value,
                range: Span {
                    start: tokens[cursor].text_range().start().into(),
                    end: close.text_range().end().into(),
                },
            });
            cursor += 4;
        }
    }
    Ok(if uses.is_empty() {
        Answer::IndexRefutableSlice(None)
    } else {
        Answer::IndexRefutableSlice(Some(IndexRefutableSliceEvidence { needs_ref, uses }))
    })
}

fn literal_index(expression: &ast::Expr) -> Option<u64> {
    let ast::Expr::Literal(literal) = expression else {
        return None;
    };
    literal.token().and_then(|token| token.text().parse().ok())
}

fn read_only_index(index: &ra_ap_syntax::SyntaxNode) -> bool {
    index.parent().is_some_and(|parent| {
        ast::RefExpr::cast(parent)
            .is_some_and(|reference| reference.mut_token().is_none())
    })
}

fn to_span(range: ra_ap_syntax::TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}
