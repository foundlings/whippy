use crate::{
    string_sites::{one_argument, peel},
    written_msrv::{self, Msrv},
};
use ra_ap_syntax::{
    AstNode, Direction, Edition, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, RangeItem},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, AsciiScalar, Ask, Facts, ReferenceKind, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_is_ascii_check",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    scalar: AsciiScalar,
    receiver: String,
    predicate: &'static str,
    msrv: Msrv,
    minimum: (u32, u32),
}

use crate::SourceEdit as Change;

fn predicate(pattern: &str) -> Option<(AsciiScalar, &'static str)> {
    let mut ranges = Vec::new();
    let pattern = pattern.strip_prefix('|').unwrap_or(pattern);
    let byte = pattern.starts_with("b'");
    for part in pattern.split('|') {
        let (start, end) = part.split_once("..=")?;
        if byte != start.starts_with("b'") || byte != end.starts_with("b'") {
            return None;
        }
        ranges.push((
            start.strip_prefix('b').unwrap_or(start),
            end.strip_prefix('b').unwrap_or(end),
        ));
        if ranges.len() > 3 {
            return None;
        }
    }
    ranges.sort_unstable();
    let method = match ranges.as_slice() {
        [("'a'", "'z'")] => "is_ascii_lowercase",
        [("'A'", "'Z'")] => "is_ascii_uppercase",
        [("'0'", "'9'")] => "is_ascii_digit",
        [("'A'", "'Z'"), ("'a'", "'z'")] => "is_ascii_alphabetic",
        [("'0'", "'9'"), ("'A'", "'F'"), ("'a'", "'f'")] => "is_ascii_hexdigit",
        _ => return None,
    };
    Some((
        if byte {
            AsciiScalar::Byte
        } else {
            AsciiScalar::Character
        },
        method,
    ))
}

fn method(call: &ast::MethodCallExpr) -> Option<(ast::Expr, String)> {
    if call.name_ref()?.text() != "contains" {
        return None;
    }
    let ast::Expr::RangeExpr(range) = peel(call.receiver()?)? else {
        return None;
    };
    if range.op_kind()? != ast::RangeOp::Inclusive {
        return None;
    }
    let (ast::Expr::Literal(start), ast::Expr::Literal(end)) = (range.start()?, range.end()?)
    else {
        return None;
    };
    Some((one_argument(call)?, format!("{start}..={end}")))
}

fn matches_tree(tree: &ast::TokenTree, edition: Edition) -> Option<(TextRange, ast::Expr, String)> {
    let node = tree.syntax();
    let parent = node.parent()?;
    let range = if let Some(call) = ast::MacroCall::cast(parent.clone()) {
        if call.path()?.segment()?.name_ref()?.text() != "matches" {
            return None;
        }
        call.syntax().text_range()
    } else {
        if !ast::TokenTree::can_cast(parent.kind()) {
            return None;
        }
        let mut before = node
            .siblings_with_tokens(Direction::Prev)
            .skip(1)
            .filter(|t| !t.kind().is_trivia());
        if before.next()?.kind() != SyntaxKind::BANG {
            return None;
        }
        let name = before.next()?.into_token()?;
        if name.text() != "matches" {
            return None;
        }
        name.text_range().cover(node.text_range())
    };
    let mut tokens = node
        .children_with_tokens()
        .filter(|t| !t.kind().is_trivia())
        .skip(1);
    let comma = tokens.find(|t| t.kind() == SyntaxKind::COMMA)?;
    let mut pattern = String::new();
    for token in tokens {
        if matches!(
            token.kind(),
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACK | SyntaxKind::R_CURLY
        ) {
            break;
        }
        pattern.push_str(token.into_token()?.text());
    }
    if pattern.ends_with(',') {
        pattern.pop();
    }
    let start = node
        .first_token()?
        .text_range()
        .end()
        .checked_sub(node.text_range().start())?;
    let end = comma
        .text_range()
        .start()
        .checked_sub(node.text_range().start())?;
    let source = node.text().slice(TextRange::new(start, end)).to_string();
    let parsed = ast::Expr::parse(source.trim(), edition);
    if !parsed.errors().is_empty() {
        return None;
    }
    Some((range, parsed.tree(), pattern))
}

fn receiver(mut expr: ast::Expr) -> Option<String> {
    loop {
        expr = peel(expr)?;
        if let ast::Expr::RefExpr(reference) = expr {
            expr = reference.expr()?;
        } else if let ast::Expr::PrefixExpr(prefix) = &expr
            && prefix.op_kind() == Some(ast::UnaryOp::Deref)
        {
            expr = prefix.expr()?;
        } else {
            break;
        }
    }
    Some(
        if matches!(
            expr,
            ast::Expr::BinExpr(_)
                | ast::Expr::CastExpr(_)
                | ast::Expr::PrefixExpr(_)
                | ast::Expr::IfExpr(_)
        ) {
            format!("({expr})")
        } else {
            expr.to_string()
        },
    )
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode, edition: Edition) -> Option<Self> {
        let (range, arg, pattern) = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let (arg, pattern) = method(&call)?;
            (crate::code_range(node), arg, pattern)
        } else {
            matches_tree(&ast::TokenTree::cast(node.clone())?, edition)?
        };
        let (scalar, predicate) = predicate(&pattern)?;
        let minimum = if crate::saturating_guard::in_constant_context(node) {
            (1, 47)
        } else {
            (1, 24)
        };
        let msrv = written_msrv::inherited(node)?;
        if let Msrv::Explicit(major, minor) = msrv
            && (major, minor) < minimum
        {
            return None;
        }
        Some(Self {
            range,
            scalar,
            receiver: receiver(arg)?,
            predicate,
            msrv,
            minimum,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::AsciiReceiver)
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<(Candidate, Vec<Change>)> {
        if self.msrv == Msrv::Unspecified {
            if let Some(msrv) = configured {
                if written_msrv::parse(msrv)? < self.minimum {
                    return None;
                }
            } else if manifest
                .is_some_and(|v| v < (u64::from(self.minimum.0), u64::from(self.minimum.1)))
            {
                return None;
            }
        }
        let q = self.question();
        let Answer::AsciiReceiver(Some(info)) = facts.answer(q.span, q.want)? else {
            return None;
        };
        if info.scalar != self.scalar {
            return None;
        }
        let mut edits = vec![Change {
            range: self.range,
            replacement: format!("{}.{}()", self.receiver, self.predicate),
        }];
        if let Some((span, layers)) = &info.inferred_parameter {
            let mut ty = String::new();
            for layer in layers {
                ty.push_str(match layer {
                    ReferenceKind::Shared => "&",
                    ReferenceKind::Mutable => "&mut ",
                });
            }
            ty.push_str(match self.scalar {
                AsciiScalar::Character => "char",
                AsciiScalar::Byte => "u8",
            });
            edits.push(Change {
                range: TextRange::new(span.start.into(), span.end.into()),
                replacement: format!("{}: {ty}", self.receiver),
            });
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "manual check for common ascii range",
            },
            edits,
        ))
    }
}

#[cfg(test)]
#[path = "tests/manual_is_ascii_check.rs"]
mod tests;
