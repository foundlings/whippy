//! Repeated grouping and redundant grouping in single-argument calls.
use ra_ap_syntax::{AstNode, Edition, SyntaxNode, TextRange, TextSize, ast};
use ra_ap_syntax::ast::HasArgList;
use whippy_evidence::{Answer, Ask, Facts, MacroOperand, Span, Want};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::double_parens",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let group = ast::ParenExpr::cast(node.clone())?;
    group.r_paren_token()?;
    let inner = group.expr()?;
    let nested = matches!(inner, ast::Expr::ParenExpr(_) | ast::Expr::TupleExpr(_));
    let sole_argument = node
        .parent()
        .and_then(ast::ArgList::cast)
        .is_some_and(|args| args.args().nth(1).is_none());
    if !nested && !sole_argument {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: super::item_span(node)?,
        message: "unnecessary parentheses",
    })
}

pub struct MacroSite {
    range: TextRange,
    query: MacroQuery,
}

#[derive(Clone, Copy)]
enum MacroQuery {
    Standard(Ask),
    Local(Ask),
}

impl MacroSite {
    #[must_use]
    pub fn range(&self) -> TextRange {
        self.range
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        match self.query {
            MacroQuery::Standard(ask) | MacroQuery::Local(ask) => ask,
        }
    }

    #[must_use]
    pub fn candidates(&self, facts: &Facts) -> Vec<Candidate> {
        let count = match (&self.query, facts.answer(self.ask().span, self.ask().want)) {
            (MacroQuery::Standard(_), Some(Answer::Holds(true))) => 1,
            (MacroQuery::Local(_), Some(Answer::Spans(spans))) => spans.len(),
            _ => 0,
        };
        (0..count)
            .map(|_| Candidate {
                lint: &LINT,
                range: self.range,
                message: "unnecessary parentheses",
            })
            .collect()
    }
}

/// Written assertion operands and local, single-arm declarative templates.
pub fn macro_sites(node: &SyntaxNode) -> Vec<MacroSite> {
    if let Some(call) = ast::MacroCall::cast(node.clone()) {
        return assertion_site(&call).into_iter().collect();
    }
    if let Some(definition) = ast::MacroRules::cast(node.clone()) {
        return template_sites(&definition);
    }
    Vec::new()
}

fn assertion_site(call: &ast::MacroCall) -> Option<MacroSite> {
    let path = call.path()?;
    if path.qualifier().is_some()
        || path.segment()?.name_ref()?.text() != "assert_eq"
        || path.coloncolon_token().is_some()
    {
        return None;
    }
    let tree = call.token_tree()?;
    let candidate = parsed_argument(&tree)?;
    let candidate = map_candidate(
        candidate,
        tree.syntax().text_range().start() + TextSize::from(1_u32),
        "fn __whippy() { __whippy_assert_eq(".len(),
    )?;
    let range = call.syntax().text_range();
    Some(MacroSite {
        range: candidate.range,
        query: MacroQuery::Standard(Ask {
            span: Span {
                start: range.start().into(),
                end: range.end().into(),
            },
            want: Want::MacroOperand(MacroOperand::StandardAssertEq),
        }),
    })
}

fn parsed_argument(tree: &ast::TokenTree) -> Option<Candidate> {
    let text = tree.syntax().text().to_string();
    let inner = text.get(1..text.len().checked_sub(1)?)?;
    let prefix = "fn __whippy() { __whippy_assert_eq(";
    let parsed = ast::SourceFile::parse(&format!("{prefix}{inner}); }}"), Edition::CURRENT);
    if !parsed.errors().is_empty() {
        return None;
    }
    let call = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(ast::CallExpr::cast)?;
    let ast::Expr::ParenExpr(first) = call.arg_list()?.args().next()? else {
        return None;
    };
    let candidate = check(first.syntax())?;
    let source = parsed.tree().syntax().text();
    if !source_shape(
        &source.to_string(),
        candidate.range,
        first.expr()?.syntax().text_range(),
    ) {
        return None;
    }
    Some(candidate)
}

fn template_sites(definition: &ast::MacroRules) -> Vec<MacroSite> {
    let Some(body) = definition.token_tree() else {
        return Vec::new();
    };
    let arms: Vec<_> = body
        .syntax()
        .children()
        .filter_map(ast::TokenTree::cast)
        .collect();
    let [_, transcriber] = arms.as_slice() else {
        return Vec::new();
    };
    let nested = transcriber
        .syntax()
        .children_with_tokens()
        .filter(|element| !element.kind().is_trivia())
        .collect::<Vec<_>>();
    let transcriber = match nested.as_slice() {
        [_, ra_ap_syntax::NodeOrToken::Node(node), _]
            if node
                .first_token()
                .is_some_and(|token| token.kind() == ra_ap_syntax::SyntaxKind::L_CURLY) =>
        {
            ast::TokenTree::cast(node.clone()).unwrap_or_else(|| transcriber.clone())
        },
        _ => transcriber.clone(),
    };
    let text = transcriber.syntax().text().to_string();
    let Some(inner) = text.get(1..text.len().saturating_sub(1)) else {
        return Vec::new();
    };
    let mut sites = Vec::new();
    let mut segments = Vec::new();
    let mut segment_start = 0_usize;
    let content_start = transcriber.syntax().text_range().start() + TextSize::from(1_u32);
    for token in transcriber
        .syntax()
        .children_with_tokens()
        .filter_map(|element| element.into_token())
    {
        if token.kind() == ra_ap_syntax::SyntaxKind::SEMICOLON {
            let Ok(end) = usize::try_from(u32::from(token.text_range().start() - content_start))
            else {
                return Vec::new();
            };
            let Some(segment) = inner.get(segment_start..=end) else {
                return Vec::new();
            };
            segments.push((segment_start, segment.to_owned()));
            let Some(next_start) = end.checked_add(1) else {
                return Vec::new();
            };
            segment_start = next_start;
        }
    }
    let Some(segment) = inner.get(segment_start..) else {
        return Vec::new();
    };
    segments.push((segment_start, segment.to_owned()));
    for (offset, segment) in segments {
        if segment.trim().is_empty() || segment.contains('$') {
            continue;
        }
        let prefix = "fn __whippy() {";
        let parsed = ast::SourceFile::parse(&format!("{prefix}{segment}}}"), Edition::CURRENT);
        if !parsed.errors().is_empty() {
            continue;
        }
        let Ok(offset) = u32::try_from(offset) else {
            continue;
        };
        let source_start = content_start + TextSize::from(offset);
        let source = parsed.tree().syntax().text().to_string();
        for expression in parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(ast::ParenExpr::cast)
        {
            if let Some(candidate) = check(expression.syntax())
                && let Some(inner) = expression.expr()
                && (expression
                    .syntax()
                    .parent()
                    .and_then(ast::ArgList::cast)
                    .is_some()
                    || source_shape(&source, candidate.range, inner.syntax().text_range()))
                && let Some(candidate) = map_candidate(candidate, source_start, prefix.len())
            {
                let range = definition.syntax().text_range();
                sites.push(MacroSite {
                    range: candidate.range,
                    query: MacroQuery::Local(Ask {
                        span: Span {
                            start: range.start().into(),
                            end: range.end().into(),
                        },
                        want: Want::LocalMacroInvocations,
                    }),
                });
            }
        }
    }
    sites
}

fn source_shape(source: &str, outer: TextRange, inner: TextRange) -> bool {
    let Ok(outer_start) = usize::try_from(u32::from(outer.start())) else {
        return false;
    };
    let Ok(inner_start) = usize::try_from(u32::from(inner.start())) else {
        return false;
    };
    let Ok(inner_end) = usize::try_from(u32::from(inner.end())) else {
        return false;
    };
    let Ok(outer_end) = usize::try_from(u32::from(outer.end())) else {
        return false;
    };
    let Some(before) = source.get(outer_start..inner_start) else {
        return false;
    };
    let Some(inner_text) = source.get(inner_start..inner_end) else {
        return false;
    };
    let Some(after) = source.get(inner_end..outer_end) else {
        return false;
    };
    before.trim_end().ends_with('(')
        && inner_text.starts_with('(')
        && inner_text.ends_with(')')
        && after.trim_start().starts_with(')')
        && !inner_text
            .trim_start_matches('(')
            .trim_start()
            .starts_with("$(")
}

fn map_candidate(
    mut candidate: Candidate,
    source_start: TextSize,
    prefix: usize,
) -> Option<Candidate> {
    let mapped = |offset: TextSize| {
        let relative = u32::from(offset).checked_sub(u32::try_from(prefix).ok()?)?;
        let start = u32::from(source_start).checked_add(relative)?;
        Some(TextSize::from(start))
    };
    candidate.range = TextRange::new(
        mapped(candidate.range.start())?,
        mapped(candidate.range.end())?,
    );
    Some(candidate)
}

#[cfg(test)]
#[path = "tests/double_parens.rs"]
mod tests;
