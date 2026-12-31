use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_rotate",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

use crate::{pattern_sites::ask, tail_position::unparenthesized};
use ra_ap_syntax::{TextRange, ast::HasName};
use whippy_evidence::{Answer, Ask, Constant, Facts, Type, Want};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
}

struct Shift {
    direction: Direction,
    amount: String,
    value: Ask,
}

enum Complement {
    Subtract(Ask),
    Xor(Ask),
}

impl Complement {
    fn question(&self) -> Ask {
        match self {
            Self::Subtract(q) | Self::Xor(q) => *q,
        }
    }
    fn matches(&self, facts: &Facts, width: i128) -> bool {
        let expected = match self {
            Self::Subtract(_) => width,
            Self::Xor(_) => {
                let Some(mask) = width.checked_sub(1) else {
                    return false;
                };
                mask
            },
        };
        integer(facts, self.question()) == Some(expected)
    }
}

pub struct Site {
    pub range: TextRange,
    result: Ask,
    operand: Ask,
    receiver: String,
    left: Shift,
    right: Shift,
    complement: Option<(Complement, Direction)>,
}

fn integer(facts: &Facts, q: Ask) -> Option<i128> {
    let Answer::Constant(Constant::Integer(value)) = facts.answer(q.span, q.want)? else {
        return None;
    };
    Some(*value)
}

fn parts(expr: ast::Expr) -> Option<(Direction, ast::Expr, ast::Expr)> {
    let ast::Expr::BinExpr(bin) = unparenthesized(expr)? else {
        return None;
    };
    let direction = match bin.op_token()?.text() {
        "<<" => Direction::Left,
        ">>" => Direction::Right,
        _ => return None,
    };
    Some((
        direction,
        unparenthesized(bin.lhs()?)?,
        unparenthesized(bin.rhs()?)?,
    ))
}

// A repeated invocation is safe here only for a visible, single-arm field
// projection on a bare name. Arbitrary macro bodies may evaluate calls.
fn projection(expr: &ast::MacroExpr) -> Option<()> {
    let call = expr.macro_call()?;
    let name = call.path()?.as_single_name_ref()?;
    let args = call.token_tree()?;
    let tokens = |tree: ast::TokenTree| {
        tree.syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .filter(|t| !t.kind().is_trivia())
            .collect::<Vec<_>>()
    };
    let input = tokens(args);
    let [_, arg, _] = input.as_slice() else {
        return None;
    };
    if arg.kind() != ra_ap_syntax::SyntaxKind::IDENT {
        return None;
    }
    let definition = expr.syntax().ancestors().find_map(|scope| {
        scope
            .children()
            .filter_map(ast::MacroRules::cast)
            .filter(|m| {
                m.syntax().text_range().end() <= expr.syntax().text_range().start()
                    && m.name().is_some_and(|n| n.text() == name.text())
            })
            .last()
    })?;
    let body = tokens(definition.token_tree()?);
    let words = body
        .iter()
        .map(ra_ap_syntax::SyntaxToken::text)
        .collect::<Vec<_>>();
    let [
        "{",
        "(",
        "$",
        param,
        ":",
        "expr",
        ")",
        "=",
        ">",
        "{",
        "$",
        used,
        ".",
        field,
        "}",
        tail @ ..,
    ] = words.as_slice()
    else {
        return None;
    };
    (param == used && !field.is_empty() && matches!(tail, ["}"] | [";", "}"])).then_some(())
}

fn repeatable(expr: &ast::Expr) -> bool {
    expr.syntax().descendants().filter_map(ast::Expr::cast).all(|e|{
        if let ast::Expr::MacroExpr(m)=&e {return projection(m).is_some();}
        matches!(e,ast::Expr::Literal(_)|ast::Expr::PathExpr(_)|ast::Expr::FieldExpr(_)|ast::Expr::CastExpr(_)|ast::Expr::ParenExpr(_))
        || matches!(e,ast::Expr::BinExpr(ref b) if matches!(b.op_kind(),Some(ast::BinaryOp::ArithOp(_))))
    })
}

fn complement(simple: &ast::Expr, other: &ast::Expr) -> Option<Complement> {
    let ast::Expr::BinExpr(bin) = other else {
        return None;
    };
    if unparenthesized(bin.rhs()?)?.syntax().text() != simple.syntax().text() {
        return None;
    }
    let base = ask(&bin.lhs()?, Want::DirectConstant);
    match bin.op_token()?.text() {
        "-" => Some(Complement::Subtract(base)),
        "^" => Some(Complement::Xor(base)),
        _ => None,
    }
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let bin = ast::BinExpr::cast(node.clone())?;
        if !matches!(bin.op_token()?.text(), "|" | "+") {
            return None;
        }
        let (first, l, a) = parts(bin.lhs()?)?;
        let (second, r, b) = parts(bin.rhs()?)?;
        if first == second
            || l.syntax().text() != r.syntax().text()
            || !repeatable(&l)
            || !repeatable(&a)
            || !repeatable(&b)
        {
            return None;
        }
        let receiver = if matches!(l, ast::Expr::CastExpr(_) | ast::Expr::BinExpr(_)) {
            format!("({l})")
        } else {
            l.to_string()
        };
        let shift = |direction, expr: &ast::Expr| Shift {
            direction,
            amount: expr.to_string(),
            value: ask(expr, Want::DirectConstant),
        };
        Some(Self {
            range: node.text_range(),
            result: ask(&bin, Want::Type),
            operand: ask(&l, Want::Type),
            receiver,
            left: shift(first, &a),
            right: shift(second, &b),
            complement: complement(&a, &b)
                .map(|c| (c, first))
                .or_else(|| complement(&b, &a).map(|c| (c, second))),
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [self.result, self.operand, self.left.value, self.right.value]
            .into_iter()
            .chain(self.complement.as_ref().map(|(c, _)| c.question()))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        let Answer::Type(Type::Integer(ty)) = facts.answer(self.result.span, self.result.want)?
        else {
            return None;
        };
        if !matches!(facts.answer(self.operand.span,self.operand.want)?,Answer::Type(Type::Integer(t)) if ty==t)
        {
            return None;
        }
        let width = match ty.as_str() {
            "i8" | "u8" => 8,
            "i16" | "u16" => 16,
            "i32" | "u32" => 32,
            "i64" | "u64" => 64,
            "i128" | "u128" => 128,
            _ => return None,
        };
        let selected = if let (Some(a), Some(b)) = (
            integer(facts, self.left.value),
            integer(facts, self.right.value),
        ) && a >= 0
            && b >= 0
            && a.checked_add(b) == Some(width)
        {
            if a < b { &self.left } else { &self.right }
        } else {
            let (form, dir) = self.complement.as_ref()?;
            if !form.matches(facts, width) {
                return None;
            }
            if *dir == self.left.direction {
                &self.left
            } else {
                &self.right
            }
        };
        let method = match selected.direction {
            Direction::Left => "rotate_left",
            Direction::Right => "rotate_right",
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "there is no need to manually implement bit rotation",
            },
            format!("{}.{method}({})", self.receiver, selected.amount),
        ))
    }
}

#[cfg(test)]
#[path = "tests/manual_rotate.rs"]
mod tests;
