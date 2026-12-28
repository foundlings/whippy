use std::num::NonZeroU64;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasGenericParams};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::large_const_arrays",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

pub struct Constant {
    pub range: TextRange,
    arrays: Vec<Array>,
}

enum Array {
    Layout(TextRange),
    Elements {
        element: TextRange,
        count: NonZeroU64,
    },
}

impl Array {
    fn bound(&self, threshold: u64) -> Option<Ask> {
        let (range, threshold) = match *self {
            Self::Layout(range) => (range, threshold),
            Self::Elements { element, count } => (element, threshold.div_euclid(count.get())),
        };
        Some(crate::ask(
            range,
            Want::WrittenTypeSmallerThan(threshold.checked_add(1)?),
        ))
    }
}

impl Constant {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let item = ast::Const::cast(node.clone())?;
        if ast::AssocItemList::can_cast(node.parent()?.kind())
            || item.generic_param_list().is_some()
            || item.where_clause().is_some()
        {
            return None;
        }
        let mut arrays = Vec::new();
        written_arrays(&item.ty()?, &mut arrays);
        if arrays.is_empty() {
            return None;
        }
        let range = node
            .children_with_tokens()
            .find(|element| !element.kind().is_trivia() && !ast::Attr::can_cast(element.kind()))?
            .text_range()
            .start();
        Some(Self {
            range: TextRange::new(range, node.text_range().end()),
            arrays,
        })
    }

    pub fn questions(&self, threshold: u64) -> impl Iterator<Item = Ask> + '_ {
        self.arrays
            .iter()
            .filter_map(move |array| array.bound(threshold))
            .flat_map(|bound| {
                [
                    bound,
                    Ask {
                        span: bound.span,
                        want: Want::WrittenTypeSmallerThan(u64::MAX),
                    },
                ]
            })
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, threshold: u64) -> Option<Candidate> {
        let oversized = self
            .arrays
            .iter()
            .filter_map(|array| array.bound(threshold))
            .any(|test| {
                // A negative answer can also mean a generic or unsized type. The
                // second bound certifies that the worker computed a concrete layout.
                matches!(
                    facts.answer(test.span, test.want),
                    Some(Answer::Holds(false))
                ) && facts.holds(test.span, Want::WrittenTypeSmallerThan(u64::MAX))
            });
        oversized.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "large array defined as const",
        })
    }
}

fn written_arrays(ty: &ast::Type, arrays: &mut Vec<Array>) {
    match ty {
        ast::Type::ArrayType(array) => {
            match array
                .const_arg()
                .and_then(|arg| arg.expr())
                .and_then(written_count)
            {
                Some(0) => {},
                Some(count) => {
                    if let (Some(ty), Some(count)) = (array.ty(), NonZeroU64::new(count)) {
                        arrays.push(Array::Elements {
                            element: ty.syntax().text_range(),
                            count,
                        });
                    }
                },
                None => arrays.push(Array::Layout(array.syntax().text_range())),
            }
        },

        ast::Type::TupleType(tuple) => {
            for field in tuple.fields() {
                written_arrays(&field, arrays);
            }
        },
        ast::Type::ParenType(parentheses) => {
            if let Some(inner) = parentheses.ty() {
                written_arrays(&inner, arrays);
            }
        },
        ast::Type::DynTraitType(_)
        | ast::Type::FnPtrType(_)
        | ast::Type::ForType(_)
        | ast::Type::ImplTraitType(_)
        | ast::Type::InferType(_)
        | ast::Type::MacroType(_)
        | ast::Type::NeverType(_)
        | ast::Type::PathType(_)
        | ast::Type::PatternType(_)
        | ast::Type::PtrType(_)
        | ast::Type::RefType(_)
        | ast::Type::SliceType(_) => {},
    }
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only direct integer expressions give a written array length"
)]
fn written_count(expression: ast::Expr) -> Option<u64> {
    match expression {
        ast::Expr::Literal(literal) => {
            let ast::LiteralKind::IntNumber(number) = literal.kind() else {
                return None;
            };
            matches!(number.suffix(), None | Some("usize")).then_some(())?;
            u64::try_from(number.value().ok()?).ok()
        },
        ast::Expr::ParenExpr(parentheses) => written_count(parentheses.expr()?),
        ast::Expr::BinExpr(binary) => {
            use ast::{ArithOp, BinaryOp};
            let left = written_count(binary.lhs()?)?;
            let right = written_count(binary.rhs()?)?;
            match binary.op_kind()? {
                BinaryOp::ArithOp(ArithOp::Add) => left.checked_add(right),
                BinaryOp::ArithOp(ArithOp::Sub) => left.checked_sub(right),
                BinaryOp::ArithOp(ArithOp::Mul) => left.checked_mul(right),
                BinaryOp::ArithOp(
                    ArithOp::Div
                    | ArithOp::Rem
                    | ArithOp::Shl
                    | ArithOp::Shr
                    | ArithOp::BitXor
                    | ArithOp::BitOr
                    | ArithOp::BitAnd,
                )
                | BinaryOp::LogicOp(_)
                | BinaryOp::CmpOp(_)
                | BinaryOp::Assignment { .. } => None,
            }
        },
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/large_const_arrays.rs"]
mod tests;
