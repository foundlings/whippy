//! Two-arm matches with an empty, unguarded fallback.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::single_match",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct TwoArms {
    pub range: TextRange,
    pub(crate) fallback: Fallback,
    pattern: Pattern,
    pub boolean: bool,
    subject: Subject,
}

enum Subject {
    Unconstrained,
    StandardVariants { span: Span, kind: StandardVariants },
}

enum StandardVariants {
    Option,
    Result,
}

pub(crate) enum Fallback {
    Empty,
    Block,
}

enum Pattern {
    Equality,
    Destructure,
    Irrefutable,
}

impl TwoArms {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let matching = ast::MatchExpr::cast(node.clone())?;
        let mut arms = crate::pattern_sites::complete_arms(&matching)?.arms();
        let first = arms.next()?;
        let second = arms.next()?;
        if arms.next().is_some()
            || [&first, &second]
                .into_iter()
                .any(|arm| arm.guard().is_some() || crate::pattern_sites::conditional(arm))
        {
            return None;
        }
        first.expr()?;
        let first_pattern = crate::pattern_sites::unparenthesized(first.pat()?)?;
        if matches!(first_pattern, ast::Pat::OrPat(_)) {
            return None;
        }
        let second_pattern = crate::pattern_sites::unparenthesized(second.pat()?)?;
        let first_boolean = bool_pattern(&first_pattern);
        let complementary_bool = first_boolean
            .zip(bool_pattern(&second_pattern))
            .is_some_and(|(left, right)| left != right);
        let subject = matching.expr()?;
        let subject_kind =
            if matches!(second_pattern, ast::Pat::WildcardPat(_)) || complementary_bool {
                Subject::Unconstrained
            } else {
                let kind = complementary_variants(&first_pattern, &second_pattern)?;
                let range = subject.syntax().text_range();
                Subject::StandardVariants {
                    span: Span {
                        start: range.start().into(),
                        end: range.end().into(),
                    },
                    kind,
                }
            };

        let fallback = fallback_kind(second.expr()?)?;
        let irrefutable =
            crate::if_same_then_else::same_tokens(subject.syntax(), first_pattern.syntax());
        let mut pattern = first_pattern;
        while let ast::Pat::RefPat(reference) = pattern {
            pattern = crate::pattern_sites::unparenthesized(reference.pat()?)?;
        }
        let kind = if irrefutable {
            Pattern::Irrefutable
        } else if matches!(pattern, ast::Pat::LiteralPat(literal) if literal.literal().is_some_and(
            |literal| matches!(literal.kind(), ast::LiteralKind::IntNumber(_) | ast::LiteralKind::Char(_) | ast::LiteralKind::String(_))))
        {
            Pattern::Equality
        } else {
            Pattern::Destructure
        };
        Some(Self {
            range: crate::pattern_sites::match_range(&matching)?,
            fallback,
            pattern: kind,
            boolean: first_boolean.is_some() || complementary_bool,
            subject: subject_kind,
        })
    }

    #[must_use]
    pub fn question(&self) -> Option<Ask> {
        match self.subject {
            Subject::Unconstrained => None,
            Subject::StandardVariants { span, .. } => Some(Ask {
                span,
                want: Want::Type,
            }),
        }
    }

    #[must_use]
    pub fn lint(&self) -> &'static Lint<'static> {
        match self.fallback {
            Fallback::Empty => &LINT,
            Fallback::Block => &crate::single_match_else::LINT,
        }
    }

    pub(crate) fn confirmed(&self, facts: &Facts) -> bool {
        let Subject::StandardVariants { span, ref kind } = self.subject else {
            return true;
        };
        let name = match kind {
            StandardVariants::Option => "option::Option",
            StandardVariants::Result => "result::Result",
        };
        let Some(mut found) = facts.type_of(span) else {
            return false;
        };
        while let Type::Reference(inner) = found {
            found = inner;
        }
        matches!(found, Type::Adt { origin: Origin::Builtin, path, .. } if path == name)
    }

    pub(crate) fn candidate(&self, lint: &'static Lint<'static>) -> Candidate {
        Candidate {
            lint,
            range: self.range,
            message: match self.pattern {
                Pattern::Irrefutable => "this pattern is irrefutable, `match` is useless",
                Pattern::Equality => {
                    "you seem to be trying to use `match` for an equality check. Consider using `if`"
                },
                Pattern::Destructure => {
                    "you seem to be trying to use `match` for destructuring a single pattern. Consider using `if let`"
                },
            },
        }
    }
}

fn bare_variant(pattern: &ast::Pat) -> Option<String> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other patterns do not name a variant"
    )]
    match pattern {
        ast::Pat::IdentPat(binding) => {
            use ast::HasName;
            if binding.pat().is_some()
                || binding.ref_token().is_some()
                || binding.mut_token().is_some()
            {
                return None;
            }
            Some(binding.name()?.text().to_string())
        },
        ast::Pat::PathPat(_) | ast::Pat::TupleStructPat(_) => Some(
            pattern
                .syntax()
                .children()
                .find_map(ast::Path::cast)?
                .segment()?
                .name_ref()?
                .text()
                .to_owned(),
        ),
        _ => None,
    }
}

fn complementary_variants(first: &ast::Pat, second: &ast::Pat) -> Option<StandardVariants> {
    let first_name = bare_variant(first)?;
    let second_name = bare_variant(second)?;
    if let ast::Pat::TupleStructPat(pattern) = second
        && !pattern
            .fields()
            .all(|field| matches!(field, ast::Pat::WildcardPat(_) | ast::Pat::RestPat(_)))
    {
        return None;
    }
    match (first_name.as_str(), second_name.as_str()) {
        ("Some", "None") | ("None", "Some") => Some(StandardVariants::Option),
        ("Ok", "Err") | ("Err", "Ok") => Some(StandardVariants::Result),
        _ => None,
    }
}

fn bool_pattern(pattern: &ast::Pat) -> Option<bool> {
    let ast::Pat::LiteralPat(pattern) = pattern else {
        return None;
    };
    let ast::LiteralKind::Bool(value) = pattern.literal()?.kind() else {
        return None;
    };
    Some(value)
}

fn fallback_kind(mut body: ast::Expr) -> Option<Fallback> {
    let original = body.clone();
    let comment = original
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .any(|token| token.kind() == ra_ap_syntax::SyntaxKind::COMMENT);

    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "other expressions may execute work"
        )]
        match body {
            ast::Expr::TupleExpr(ref tuple) if tuple.fields().next().is_none() && !comment => {
                return Some(Fallback::Empty);
            },
            ast::Expr::BlockExpr(block) => {
                let statements = block.stmt_list()?;
                let mut items = statements.statements();
                if items.next().is_some() {
                    break;
                }
                let Some(tail) = statements.tail_expr() else {
                    return if comment {
                        break;
                    } else {
                        Some(Fallback::Empty)
                    };
                };
                body = tail;
            },
            _ => break,
        }
    }
    let ast::Expr::BlockExpr(block) = original else {
        return None;
    };
    let statements = block.stmt_list()?;
    let count = statements.statements().take(2).count();
    match (count, statements.tail_expr().is_some()) {
        (0, true) | (1, false) => None,
        _ => Some(Fallback::Block),
    }
}

#[must_use]
pub fn check(site: &TwoArms, facts: &Facts) -> Option<Candidate> {
    (matches!(site.fallback, Fallback::Empty) && site.confirmed(facts))
        .then(|| site.candidate(&LINT))
}

#[cfg(test)]
#[path = "tests/single_match.rs"]
mod tests;
