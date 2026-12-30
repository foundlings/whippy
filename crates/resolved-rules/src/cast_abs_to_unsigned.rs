use crate::cast_lossless::{Cast, Signedness, integer_width};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Type};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cast_abs_to_unsigned",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

use ra_ap_syntax::{AstNode, SyntaxNode, ast};

pub struct Site {
    pub cast: Cast,
    pub replacement: String,
}

impl Site {
    #[must_use]
    pub fn assertion(
        call: &SyntaxNode,
        operand: ast::Expr,
        source: &dyn Fn(ra_ap_syntax::TextRange) -> Option<ra_ap_syntax::TextRange>,
    ) -> Option<Self> {
        let mut expr = operand;
        while let ast::Expr::ParenExpr(paren) = expr {
            expr = paren.expr()?;
        }
        let node = expr.syntax();
        let cast = Cast::lower(node)?;
        if !cast.is_abs_method() {
            return None;
        }
        Self::lower(node, cast.in_assertion(call, source)?)
    }

    #[must_use]
    pub fn lower(node: &SyntaxNode, cast: Cast) -> Option<Self> {
        if !cast.is_abs_method() {
            return None;
        }
        let ast::Expr::MethodCallExpr(method) = ast::CastExpr::cast(node.clone())?.expr()? else {
            return None;
        };
        let receiver = method.receiver()?;
        Some(Self {
            cast,
            replacement: format!("{}.unsigned_abs()", receiver.syntax()),
        })
    }
}

#[must_use]
pub fn check(
    cast: &Cast,
    facts: &Facts,
    configured: Option<&str>,
    manifest: Option<(u64, u64)>,
) -> Option<(Candidate, String)> {
    if !cast.is_runtime()
        || cast.has_macro_tokens()
        || !cast.is_abs_method()
        || !cast.supports((1, 51), configured, manifest)
    {
        return None;
    }
    let [source_ask, target_ask] = cast.asks();
    let from = facts.type_of(source_ask.span)?;
    let to = facts.type_of(target_ask.span)?;
    let (Type::Integer(source), Type::Integer(target)) = (from, to) else {
        return None;
    };
    let (Signedness::Signed, source_width) = integer_width(from)? else {
        return None;
    };
    let (Signedness::Unsigned, target_width) = integer_width(to)? else {
        return None;
    };
    Some((
        Candidate {
            lint: &LINT,
            range: if source_width == target_width {
                cast.range
            } else {
                cast.operand_range()
            },
            message: "casting the result of `abs()` to an unsigned type",
        },
        format!("casting the result of `{source}::abs()` to {target}"),
    ))
}

#[cfg(test)]
#[path = "tests/cast_abs_to_unsigned.rs"]
mod tests;
