use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, BinaryOp, Expr, LogicOp, Ordering},
};
use whippy_candidate::Candidate;
use whippy_evidence::Facts;
use whippy_levels::{Level, Lint};

use crate::ordered_comparisons::Conjunction;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_range_contains",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    comparison: Conjunction,
    conjunction: bool,
    edit_operands: Option<(String, String, String, bool)>,
}

impl Site {
    #[must_use]
    pub fn lower(left: Expr, right: Expr, range: TextRange, conjunction: bool) -> Option<Self> {
        if crate::saturating_guard::in_constant_context(left.syntax())
            || !crate::written_msrv::supports_at(left.syntax(), (1, 35))
        {
            return None;
        }
        let expected = if conjunction {
            LogicOp::And
        } else {
            LogicOp::Or
        };
        // Each outer binary node contributes exactly one adjacent pair. A
        // parenthesized left subtree is a grouping boundary.
        let (left, range) = match left {
            Expr::BinExpr(chain) if chain.op_kind() == Some(BinaryOp::LogicOp(expected)) => {
                let last = chain.rhs()?;
                let pair = TextRange::new(
                    last.syntax().text_range().start(),
                    right.syntax().text_range().end(),
                );
                (last, pair)
            },
            other => (other, range),
        };
        let comparison = Conjunction::interval(
            crate::operator_value::strip(left.clone())?,
            crate::operator_value::strip(right.clone())?,
            range,
        )?;
        let edit_operands = literal_interval_operands(&left, &right, conjunction)
            .filter(|_| !has_comment(&right, range));
        Some(Self {
            range,
            comparison,
            conjunction,
            edit_operands,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<whippy_evidence::Ask> {
        self.comparison.asks()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let proof = self.comparison.prove_range(facts, self.conjunction)?;
        if proof.lhs == proof.rhs {
            return None;
        }
        let lower_strict = if self.conjunction {
            if proof.lhs == Ordering::Greater {
                proof.left_strict
            } else {
                proof.right_strict
            }
        } else if proof.lhs == Ordering::Less {
            proof.left_strict
        } else {
            proof.right_strict
        };
        if self.conjunction == lower_strict {
            return None;
        }
        let ordered = match (self.conjunction, proof.lhs) {
            (true, Ordering::Greater) => proof.constants.is_lt() || proof.constants.is_eq(),
            (true, Ordering::Less) => proof.constants.is_gt() || proof.constants.is_eq(),
            (false, Ordering::Greater) => proof.constants.is_gt(),
            (false, Ordering::Less) => proof.constants.is_lt(),
        };
        if !ordered {
            return None;
        }
        let left_is_lower = proof.lhs
            == if self.conjunction {
                Ordering::Greater
            } else {
                Ordering::Less
            };
        let upper = if left_is_lower {
            proof.right_strict
        } else {
            proof.left_strict
        };
        let inclusive = if self.conjunction { !upper } else { upper };
        let message = if self.conjunction && inclusive {
            "manual `RangeInclusive::contains` implementation"
        } else if self.conjunction {
            "manual `Range::contains` implementation"
        } else if inclusive {
            "manual `!RangeInclusive::contains` implementation"
        } else {
            "manual `!Range::contains` implementation"
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }

    #[must_use]
    pub fn edit(&self) -> Option<crate::SourceEdit> {
        let (name, lower, upper, inclusive) = self.edit_operands.as_ref()?;
        let range_operator = if *inclusive { "..=" } else { ".." };
        let replacement = if self.conjunction {
            format!("({lower}{range_operator}{upper}).contains(&{name})")
        } else {
            format!("!({lower}{range_operator}{upper}).contains(&{name})")
        };
        Some(crate::SourceEdit {
            range: self.range,
            replacement,
        })
    }
}

fn has_comment(right: &Expr, range: TextRange) -> bool {
    let Some(parent) = right.syntax().parent() else {
        return true;
    };
    parent
        .descendants_with_tokens()
        .filter_map(|part| part.into_token())
        .any(|token| {
            token.kind() == ra_ap_syntax::SyntaxKind::COMMENT
                && range.contains_range(token.text_range())
        })
}

fn name_and_literal(comparison: &Expr) -> Option<(String, String, Ordering, bool)> {
    use crate::operator_value::{literal_integer, strip};
    let Expr::BinExpr(binary) = strip(comparison.clone())? else {
        return None;
    };
    let BinaryOp::CmpOp(ast::CmpOp::Ord { ordering, strict }) = binary.op_kind()? else {
        return None;
    };
    let (left, right) = (strip(binary.lhs()?)?, strip(binary.rhs()?)?);
    let operands = |name: &Expr, value: &Expr, direction| {
        let Expr::PathExpr(path) = name else {
            return None;
        };
        if path.path()?.qualifier().is_some() {
            return None;
        }
        let name = path.path()?.segment()?.name_ref()?.text().to_string();
        let (_, unsuffixed) = literal_integer(value.clone())?;
        unsuffixed.then(|| (name, value.syntax().text().to_string(), direction, strict))
    };
    operands(&left, &right, ordering).or_else(|| {
        operands(
            &right,
            &left,
            match ordering {
                Ordering::Less => Ordering::Greater,
                Ordering::Greater => Ordering::Less,
            },
        )
    })
}

fn literal_interval_operands(
    left: &Expr,
    right: &Expr,
    conjunction: bool,
) -> Option<(String, String, String, bool)> {
    let (left_name, left_bound, left_direction, left_strict) = name_and_literal(left)?;
    let (right_name, right_bound, right_direction, right_strict) = name_and_literal(right)?;
    if left_name != right_name || left_direction == right_direction {
        return None;
    }
    let left_is_lower = left_direction
        == if conjunction {
            Ordering::Greater
        } else {
            Ordering::Less
        };
    let (lower, upper, upper_strict) = if left_is_lower {
        (left_bound, right_bound, right_strict)
    } else {
        (right_bound, left_bound, left_strict)
    };
    let inclusive = if conjunction {
        !upper_strict
    } else {
        upper_strict
    };
    Some((left_name, lower, upper, inclusive))
}

#[cfg(test)]
#[path = "tests/manual_range_contains.rs"]
mod tests;
