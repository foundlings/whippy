use crate::{
    assignment_sequence::const_context,
    msrv::{self, Msrv},
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};

pub struct Site {
    pub range: TextRange,
    requirement: Requirement,
    direction: Direction,
    pub replacement: String,
}

enum Direction {
    Degrees,
    Radians,
}

enum Requirement {
    Runtime,
    Const(Msrv),
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::BinExpr::can_cast(node.kind()) {
            return None;
        }
        let expression = ast::BinExpr::cast(node.clone())?;
        if expression.op_kind() != Some(BinaryOp::ArithOp(ArithOp::Div)) {
            return None;
        }
        let ast::Expr::BinExpr(product) = expression.lhs()? else {
            return None;
        };
        if product.op_kind() != Some(BinaryOp::ArithOp(ArithOp::Mul)) {
            return None;
        }
        let (direction, method) = match (product.rhs()?, expression.rhs()?) {
            (ast::Expr::Literal(_), ast::Expr::PathExpr(_)) => (Direction::Degrees, "to_degrees"),
            (ast::Expr::PathExpr(_), ast::Expr::Literal(_)) => (Direction::Radians, "to_radians"),
            _ => return None,
        };
        let value = product.lhs()?;
        let text = value.syntax().text().to_string();
        let receiver = match value {
            ast::Expr::Literal(lit) => {
                let ast::LiteralKind::FloatNumber(number) = lit.kind() else {
                    return None;
                };
                if number.suffix().is_some() {
                    text
                } else if text.ends_with('.') {
                    format!("{text}0_f64")
                } else {
                    format!("{text}_f64")
                }
            },
            ast::Expr::CastExpr(_) | ast::Expr::BinExpr(_) => format!("({text})"),
            ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_) | ast::Expr::ParenExpr(_) => text,
            _ => return None,
        };
        let replacement = format!("{receiver}.{method}()");
        let requirement = if const_context(node) {
            Requirement::Const(msrv::inherited(node)?)
        } else {
            Requirement::Runtime
        };
        Some(Self {
            range: node.text_range(),
            requirement,
            direction,
            replacement,
        })
    }

    #[must_use]
    pub fn available(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        match self.requirement {
            Requirement::Runtime => true,
            Requirement::Const(Msrv::Explicit(major, minor)) => (major, minor) >= (1, 85),
            Requirement::Const(Msrv::Unspecified) => configured.map_or_else(
                || manifest.is_none_or(|version| version >= (1, 85)),
                |version| msrv::parse(version).is_some_and(|version| version >= (1, 85)),
            ),
        }
    }

    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::FloatAngle,
        }
    }

    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !facts.holds(self.question().span, Want::FloatAngle) {
            return None;
        }
        Some(Candidate {
            lint: &crate::float_powf::LINT,
            range: self.range,
            message: match self.direction {
                Direction::Degrees => "conversion to degrees can be done more accurately",
                Direction::Radians => "conversion to radians can be done more accurately",
            },
        })
    }
}
