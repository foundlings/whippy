//! Find integer alternatives whose union is a single closed interval.
use ra_ap_syntax::{
    AstNode, Direction, Edition, SyntaxKind, SyntaxNode, TextRange, TextSize,
    ast::{self, HasName, LiteralKind, Pat, RangeItem, RangeOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};
use crate::range_literals::{Integer, magnitude};

const MESSAGE: &str = "this OR pattern can be rewritten using a range";

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_range_patterns",
    groups: &["clippy::all", "clippy::complexity"],
    default: Level::Warn,
};

fn integer(mut pattern: Pat) -> Option<Integer> {
    while let Pat::ParenPat(paren) = pattern {
        pattern = paren.pat()?;
    }
    let Pat::LiteralPat(pat) = pattern else {
        return None;
    };
    let LiteralKind::IntNumber(number) = pat.literal()?.kind() else {
        return None;
    };
    Some(Integer::from_magnitude(
        magnitude(&number)?,
        pat.minus_token().is_some(),
    ))
}

fn interval(mut pattern: Pat) -> Option<((Integer, Integer), u8)> {
    while let Pat::ParenPat(paren) = pattern {
        pattern = paren.pat()?;
    }
    if let Pat::RangePat(range) = pattern {
        let first = integer(range.start()?)?;
        let mut last = integer(range.end()?)?;
        if matches!(range.op_kind()?, RangeOp::Exclusive) {
            last = last.predecessor()?;
        }
        (first <= last).then_some(((first, last), 2))
    } else {
        let value = integer(pattern)?;
        Some(((value, value), 1))
    }
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    if !ast::OrPat::can_cast(node.kind()) {
        return None;
    }
    let pattern = ast::OrPat::cast(node.clone())?;
    let mut intervals = Vec::new();
    let mut weight = 0_u8;
    for alternative in pattern.pats() {
        let (bounds, count) = interval(alternative)?;
        intervals.push(bounds);
        // A written range counts like two alternatives, even with equal bounds.
        weight = weight.saturating_add(count);
    }
    if weight < 3 || intervals.len() < 2 {
        return None;
    }
    intervals.sort_unstable();
    let mut sorted = intervals.into_iter();
    let (_, mut highest) = sorted.next()?;
    for (first, last) in sorted {
        if first > highest && highest.successor() != Some(first) {
            return None;
        }
        highest = highest.max(last);
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: MESSAGE,
    })
}

pub struct MacroSite {
    pub call: TextRange,
    bang: Span,
    pattern: TextRange,
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

impl MacroSite {
    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: span(self.call),
            want: Want::MatchesCalls,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Some(Answer::Spans(calls)) = facts.answer(span(self.call), Want::MatchesCalls) else {
            return None;
        };
        calls.contains(&self.bang).then_some(Candidate {
            lint: &LINT,
            range: self.pattern,
            message: MESSAGE,
        })
    }
}

fn pattern(tree: &ast::TokenTree, edition: Edition) -> Option<TextRange> {
    // Tuples and calls form nested trees, but commas in a turbofish are
    // siblings of the argument separator. Keep the last non-trailing
    // separator before the guard. Integer alternatives contain no commas.
    let mut parts = tree
        .syntax()
        .children_with_tokens()
        .filter(|part| !part.kind().is_trivia())
        .take_while(|part| {
            !matches!(
                part.kind(),
                SyntaxKind::R_PAREN | SyntaxKind::R_BRACK | SyntaxKind::R_CURLY
            )
        });
    parts.find(|part| part.kind() == SyntaxKind::COMMA)?;
    let mut range = parts.next()?.text_range();
    let mut has_pipe = false;
    while let Some(part) = parts.next() {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only delimiters and alternation affect the token range"
        )]
        match part.kind() {
            SyntaxKind::IF_KW if has_pipe => break,
            SyntaxKind::COMMA => {
                let Some(first) = parts.next() else {
                    break;
                };
                range = first.text_range();
                has_pipe = false;
                continue;
            },
            SyntaxKind::PIPE => has_pipe = true,
            _ => {},
        }
        range = range.cover(part.text_range());
    }
    if !has_pipe {
        return None;
    }
    let text = tree
        .syntax()
        .text()
        .slice(range.checked_sub(tree.syntax().text_range().start())?);
    const PREFIX: &str = "match () { ";
    let parsed = ast::Expr::parse(&format!("{PREFIX}{text} => () }}"), edition);
    if !parsed.errors().is_empty() {
        return None;
    }
    let ast::Expr::MatchExpr(expr) = parsed.tree() else {
        return None;
    };
    let pat = expr.match_arm_list()?.arms().next()?.pat()?;
    let candidate = check(pat.syntax())?;
    candidate
        .range
        .checked_sub(TextSize::of(PREFIX))?
        .checked_add(range.start())
}

#[derive(Default)]
pub struct MacroPatterns {
    sites: Vec<MacroSite>,
    templates: std::collections::HashMap<String, Vec<(Span, TextRange)>>,
}

impl MacroPatterns {
    pub fn collect(&mut self, node: &SyntaxNode, edition: Edition) {
        if let Some(call) = ast::MacroCall::cast(node.clone()) {
            if call
                .path()
                .and_then(|path| path.segment()?.name_ref())
                .is_some_and(|name| name.text() == "matches")
                && let Some(bang) = call.excl_token()
                && let Some(pattern) = call.token_tree().and_then(|tree| pattern(&tree, edition))
            {
                self.sites.push(MacroSite {
                    call: node.text_range(),
                    bang: span(bang.text_range()),
                    pattern,
                });
            }
            return;
        }
        let Some(def) = ast::MacroRules::cast(node.clone()) else {
            return;
        };
        let Some(name) = def.name() else {
            return;
        };
        for tree in node.descendants().filter_map(ast::TokenTree::cast) {
            let mut before = tree
                .syntax()
                .siblings_with_tokens(Direction::Prev)
                .skip(1)
                .filter(|part| !part.kind().is_trivia());
            let Some(bang) = before.next().filter(|part| part.kind() == SyntaxKind::BANG) else {
                continue;
            };
            if !before
                .next()
                .and_then(ra_ap_syntax::NodeOrToken::into_token)
                .is_some_and(|token| token.text() == "matches")
            {
                continue;
            }
            let Some(pattern) = pattern(&tree, edition) else {
                continue;
            };
            self.templates
                .entry(name.text().to_string())
                .or_default()
                .push((span(bang.text_range()), pattern));
        }
    }

    pub fn finish(mut self, root: &SyntaxNode) -> Vec<MacroSite> {
        // Only files with fixed range patterns in macro definitions need a second pass.
        if !self.templates.is_empty() {
            for call in root.descendants().filter_map(ast::MacroCall::cast) {
                if let Some(name) = call.path().and_then(|path| path.segment()?.name_ref())
                    && let Some(patterns) = self.templates.get(name.text())
                {
                    let range = call.syntax().text_range();
                    self.sites
                        .extend(patterns.iter().map(|&(bang, pattern)| MacroSite {
                            call: range,
                            bang,
                            pattern,
                        }));
                }
            }
        }
        self.sites
    }
}

#[cfg(test)]
#[path = "tests/manual_range_patterns.rs"]
mod tests;
