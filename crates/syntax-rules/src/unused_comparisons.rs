//! A comparison against the minimum of a known unsigned integer is redundant.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "unused_comparisons",
    groups: &[],
    default: Level::Warn,
};

pub struct Comparison {
    pub range: TextRange,
    ask: Ask,
    op: String,
    literal_left: bool,
}

impl Comparison {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::BinExpr::cast(node.clone())?;
        let left = expression.lhs()?;
        let right = expression.rhs()?;
        let op = expression.op_token()?.text().to_string();
        if !matches!(op.as_str(), "==" | "!=" | "<" | "<=" | ">" | ">=") {
            return None;
        }
        let (value, typed, literal_left) = if integer_literal(&left).is_some() {
            (integer_literal(&left)?, right, true)
        } else if integer_literal(&right).is_some() {
            (integer_literal(&right)?, left, false)
        } else {
            return None;
        };
        if value != 0 {
            return None;
        }
        let range = expression.syntax().text_range();
        let typed_range = typed.syntax().text_range();
        Some(Self {
            range,
            ask: Ask {
                span: Span {
                    start: typed_range.start().into(),
                    end: typed_range.end().into(),
                },
                want: Want::Type,
            },
            op,
            literal_left,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.ask
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Type::Integer(name) = facts.type_of(self.ask.span)? else {
            return None;
        };
        if !name.starts_with('u') {
            return None;
        }
        let reversed = match (self.literal_left, self.op.as_str()) {
            (true, "<") => ">",
            (true, "<=") => ">=",
            (true, ">") => "<",
            (true, ">=") => "<=",
            (_, op) => op,
        };
        matches!(reversed, ">=" | "<").then_some(Candidate { lint: &LINT, range: self.range, message: "this comparison involving the minimum or maximum element for this type contains a case that is always true or always false" })
    }
}

fn integer_literal(expression: &ast::Expr) -> Option<u128> {
    let ast::Expr::Literal(literal) = expression else {
        return None;
    };
    let text = literal.syntax().text().to_string();
    (text == "0").then_some(0)
}

#[cfg(test)]
#[path = "tests/unused_comparisons.rs"]
mod tests;
