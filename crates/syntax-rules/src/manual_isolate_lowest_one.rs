use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_isolate_lowest_one",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let expression = ast::BinExpr::cast(node.clone())?;
    if expression.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::BitAnd) {
        return None;
    }
    let left = expression.lhs()?;
    let right = expression.rhs()?;
    let left_text = left.syntax().text().to_string();
    let right_text = right.syntax().text().to_string();
    let (base, negated) = if right_text == format!("{left_text}.wrapping_neg()") {
        (left_text, right_text)
    } else if left_text == format!("{right_text}.wrapping_neg()") {
        (right_text, left_text)
    } else {
        return None;
    };
    let _ = negated;
    let source = node
        .ancestors()
        .find_map(ast::Fn::cast)?
        .syntax()
        .text()
        .to_string();
    let name = base.trim();
    let has_integer_parameter =
        source.contains(&format!("{name}: u")) || source.contains(&format!("{name}: i"));
    has_integer_parameter.then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "manual implementation of `isolate_lowest_one`",
    })
}

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    value_type: Ask,
    nonzero_definition: Option<Ask>,
    signed_negation: bool,
}

struct Operand {
    name: String,
    value_type: TextRange,
    nonzero_definition: Option<TextRange>,
    negated: bool,
    signed_negation: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::BinExpr::cast(node.clone())?;
        if expression.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::BitAnd) {
            return None;
        }
        if !crate::msrv::supports_at(node, (1, 97))
            || node.ancestors().any(|ancestor| {
                ast::MacroCall::can_cast(ancestor.kind())
                    || ast::MacroRules::can_cast(ancestor.kind())
            })
        {
            return None;
        }
        let left = operand(&expression.lhs()?)?;
        let right = operand(&expression.rhs()?)?;
        let (base, negated) = if right.negated {
            (&left, &right)
        } else if left.negated {
            (&right, &left)
        } else {
            return None;
        };
        if base.name != negated.name {
            return None;
        }
        let signed_negation = negated.signed_negation;
        let nonzero_definition = base.nonzero_definition.or(negated.nonzero_definition);
        Some(Self {
            range: node.text_range(),
            value_type: crate::range_context::ask(base.value_type, Want::Type),
            nonzero_definition: nonzero_definition
                .map(|range| crate::range_context::ask(range, Want::Definition)),
            signed_negation,
        })
    }

    #[must_use]
    pub fn asks(self) -> Vec<Ask> {
        let mut asks = vec![self.value_type];
        if let Some(definition) = self.nonzero_definition {
            asks.push(definition);
        }
        asks
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let Type::Integer(integer) = facts.type_of(self.value_type.span)? else {
            return None;
        };
        if self.signed_negation && !integer.starts_with('i') {
            return None;
        }
        if let Some(ask) = self.nonzero_definition {
            let standard = matches!(facts.definition(ask.span), Some(Definition::Method {
                owner: Owner::Inherent { origin: Origin::Builtin, path }, name
            }) if name == "get" && (path.ends_with("num::nonzero::NonZero") || path.ends_with("num::NonZero")));
            if !standard {
                return None;
            }
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual implementation of `isolate_lowest_one`",
        })
    }
}

fn operand(expression: &ast::Expr) -> Option<Operand> {
    if let Some(path) = ast::PathExpr::cast(expression.syntax().clone()) {
        let written_path = path.path()?;
        if written_path.qualifier().is_some() {
            return None;
        }
        let name = written_path.segment()?.name_ref()?.text().to_string();
        return Some(Operand {
            name,
            value_type: path.syntax().text_range(),
            nonzero_definition: None,
            negated: false,
            signed_negation: false,
        });
    }
    if let Some(prefix) = ast::PrefixExpr::cast(expression.syntax().clone())
        && prefix.op_kind()? == ast::UnaryOp::Neg
    {
        let inner = prefix.expr()?;
        let mut base = operand(&inner)?;
        base.negated = true;
        base.signed_negation = true;
        return Some(base);
    }
    let method = ast::MethodCallExpr::cast(expression.syntax().clone())?;
    if method.arg_list()?.args().next().is_some() {
        return None;
    }
    let name_ref = method.name_ref()?;
    if name_ref.text() == "wrapping_neg" {
        let mut receiver = operand(&method.receiver()?)?;
        receiver.negated = true;
        return Some(receiver);
    }
    if name_ref.text() == "get" {
        let receiver = ast::PathExpr::cast(method.receiver()?.syntax().clone())?;
        let written_path = receiver.path()?;
        if written_path.qualifier().is_some() {
            return None;
        }
        let name = written_path.segment()?.name_ref()?.text().to_string();
        return Some(Operand {
            name,
            value_type: method.syntax().text_range(),
            nonzero_definition: Some(method.syntax().text_range()),
            negated: false,
            signed_negation: false,
        });
    }
    None
}

#[cfg(test)]
#[path = "tests/manual_isolate_lowest_one.rs"]
mod tests;
