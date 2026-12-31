use crate::collection_expression::{one_argument, ungroup};
use ra_ap_syntax::{ast, AstNode, Edition, SyntaxNode, TextRange, TextSize};
use whippy_candidate::Candidate;
use whippy_evidence::{collection_use::CollectionUse, Ask, Definition, Facts, Origin, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::comparison_to_empty",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    subject: Ask,
    equality_method: Option<Ask>,
    standard_print: Option<Ask>,
}

impl Site {
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Empty comparisons accept only literal and slice patterns"
    )]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (subject, kind, equality_method) = if let Some(bin) = ast::BinExpr::cast(node.clone()) {
            if !matches!(bin.op_kind()?, ast::BinaryOp::CmpOp(ast::CmpOp::Eq { .. })) {
                return None;
            }
            let left = bin.lhs()?;
            let right = bin.rhs()?;
            if let Some(kind) = empty(right.clone(), Borrowing::Direct) {
                (left, kind, None)
            } else {
                (right, empty(left, Borrowing::Direct)?, None)
            }
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            if !matches!(call.name_ref()?.text(), "eq" | "ne") {
                return None;
            }
            (
                call.receiver()?,
                empty(one_argument(&call)?, Borrowing::PeelReferences)?,
                Some(crate::ask(node.text_range(), Want::PartialEqualityMethod)),
            )
        } else {
            let condition = ast::LetExpr::cast(node.clone())?;
            let kind = match condition.pat()? {
                ast::Pat::SlicePat(slice) if slice.pats().next().is_none() => {
                    CollectionUse::EmptyArrayComparison
                },
                ast::Pat::LiteralPat(lit) => {
                    empty(ast::Expr::Literal(lit.literal()?), Borrowing::Direct)?
                },
                _ => return None,
            };
            (condition.expr()?, kind, None)
        };
        Some(Self {
            range: crate::code_range(node),
            subject: crate::ask(subject.syntax().text_range(), Want::CollectionUse(kind)),
            equality_method,
            standard_print: None,
        })
    }

    /// Lower empty string comparisons written as explicit arguments to println.
    #[must_use]
    pub fn lower_printed(node: &SyntaxNode, edition: Edition) -> Vec<Self> {
        let Some(call) = ast::MacroCall::cast(node.clone()) else {
            return Vec::new();
        };
        if !call.path().and_then(|path| path.segment()).and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text() == "println")
        {
            return Vec::new();
        }
        let Some(tree) = call.token_tree() else {
            return Vec::new();
        };
        let Some(first) = tree.syntax().first_token() else {
            return Vec::new();
        };
        let Some(last) = tree.syntax().last_token() else {
            return Vec::new();
        };
        let range = tree.syntax().text_range();
        let Some(start) = first.text_range().end().checked_sub(range.start()) else {
            return Vec::new();
        };
        let Some(end) = last.text_range().start().checked_sub(range.start()) else {
            return Vec::new();
        };
        if start > end {
            return Vec::new();
        }
        let contents = tree.syntax().text().slice(TextRange::new(start, end));
        let prefix = "k#format_args(";
        let parsed = ast::Expr::parse(&format!("{prefix}{contents})"), edition);
        if !parsed.errors().is_empty() {
            return Vec::new();
        }
        let ast::Expr::FormatArgsExpr(arguments) = parsed.tree() else {
            return Vec::new();
        };
        let macro_question = crate::ask(call.syntax().text_range(), Want::Definition);
        let macro_start = first.text_range().end();
        let offset = TextSize::of(prefix);
        let translate = |range: TextRange| {
            let start = range.start().checked_sub(offset)?;
            let end = range.end().checked_sub(offset)?;
            Some(TextRange::new(macro_start + start, macro_start + end))
        };
        arguments
            .args()
            .skip(1)
            .filter_map(|argument| argument.expr())
            .filter_map(|expression| {
                let ast::Expr::BinExpr(binary) = expression else {
                    return None;
                };
                if !matches!(
                    binary.op_kind()?,
                    ast::BinaryOp::CmpOp(ast::CmpOp::Eq { .. })
                ) {
                    return None;
                }
                let left = binary.lhs()?;
                let right = binary.rhs()?;
                let (subject, kind) = if let Some(kind) = empty(right.clone(), Borrowing::Direct) {
                    (left, kind)
                } else {
                    (right, empty(left, Borrowing::Direct)?)
                };
                let parsed_range = binary.syntax().text_range();
                Some(Self {
                    range: translate(parsed_range)?,
                    subject: crate::ask(
                        translate(subject.syntax().text_range())?,
                        Want::CollectionUse(kind),
                    ),
                    equality_method: None,
                    standard_print: Some(macro_question),
                })
            })
            .collect()
    }

    pub fn asks(self) -> impl Iterator<Item = Ask> {
        std::iter::once(self.subject)
            .chain(self.equality_method)
            .chain(self.standard_print)
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let standard_print = self.standard_print.is_none_or(|ask| {
            matches!(facts.definition(ask.span), Some(Definition::Macro {
                origin: Origin::Builtin,
                path,
                ..
            }) if path.split_once("::").is_some_and(|(library, path)| {
                matches!(library, "std" | "core") && path.rsplit("::").next() == Some("println")
            }))
        });
        (standard_print
            && std::iter::once(self.subject)
                .chain(self.equality_method)
                .all(|ask| facts.holds(ask.span, ask.want)))
            .then_some(Candidate {
                range: self.range,
                lint: &LINT,
                message: "comparison to an empty collection",
            })
    }
}

#[derive(Clone, Copy)]
enum Borrowing {
    Direct,
    PeelReferences,
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only literal syntax can denote an empty comparison operand"
)]
fn empty(expression: ast::Expr, borrowing: Borrowing) -> Option<CollectionUse> {
    let mut expr = ungroup(expression)?;
    while matches!(borrowing, Borrowing::PeelReferences)
        && let ast::Expr::RefExpr(reference) = expr
    {
        expr = ungroup(reference.expr()?)?;
    }
    match expr {
        ast::Expr::ArrayExpr(array) => match array.kind() {
            ast::ArrayExprKind::ElementList(mut elements) => elements
                .next()
                .is_none()
                .then_some(CollectionUse::EmptyArrayComparison),
            ast::ArrayExprKind::Repeat { .. } => None,
        },
        ast::Expr::Literal(literal) => {
            let ast::LiteralKind::String(string) = literal.kind() else {
                return None;
            };
            string
                .value()
                .is_ok_and(|value| value.is_empty())
                .then_some(CollectionUse::EmptyStringComparison)
        },
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/comparison_to_empty.rs"]
mod tests;
