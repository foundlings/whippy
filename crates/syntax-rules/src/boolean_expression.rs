//! Side-effect-free written operands and the type evidence their operators need.
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, ArithOp, BinaryOp, CmpOp, Expr, HasAttrs, LiteralKind, LogicOp, UnaryOp},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Type, Want};
use whippy_levels::Lint;

#[derive(Clone, Copy)]
enum Operand {
    Boolean,
    Integer(Span),
    Path(Span),
    Cast(Span),
}

impl Operand {
    fn lower(expression: &Expr) -> Option<Self> {
        let span = span(expression.syntax().text_range());
        if let Expr::Literal(literal) = expression {
            let kind = literal.kind();
            if matches!(kind, LiteralKind::Bool(_)) {
                return Some(Self::Boolean);
            }
            if matches!(kind, LiteralKind::IntNumber(_)) {
                return Some(Self::Integer(span));
            }
        }
        if let Expr::PathExpr(path) = expression
            && path.path()?.as_single_name_ref().is_some()
        {
            return Some(Self::Path(span));
        }
        if let Expr::CastExpr(cast) = expression
            && matches!(ungroup(cast.expr()?)?, Expr::PathExpr(_) | Expr::Literal(_))
        {
            return Some(Self::Cast(span));
        }
        None
    }

    fn integer_type(self, facts: &Facts) -> Option<&str> {
        let span = match self {
            Self::Path(span) | Self::Integer(span) | Self::Cast(span) => span,
            Self::Boolean => return None,
        };
        let Type::Integer(name) = facts.type_of(span)? else {
            return None;
        };
        Some(name)
    }

    fn boolean(self, facts: &Facts) -> bool {
        match self {
            Self::Boolean => true,
            Self::Integer(_) => false,
            Self::Path(span) | Self::Cast(span) => facts.holds(span, Want::Boolean),
        }
    }
}

#[derive(Clone, Copy)]
enum Requirement {
    Holds(Ask),
    SamePrimitive(Operand, Operand),
}

impl Requirement {
    fn questions(self) -> impl Iterator<Item = Ask> {
        fn ask(span: Span, want: Want) -> Option<Ask> {
            Some(Ask { span, want })
        }
        fn operands(operand: Operand) -> [Option<Ask>; 2] {
            match operand {
                Operand::Boolean => [None, None],
                Operand::Integer(span) => [ask(span, Want::Type), None],
                Operand::Path(span) => [ask(span, Want::Boolean), ask(span, Want::Type)],
                Operand::Cast(span) => [ask(span, Want::Type), None],
            }
        }
        match self {
            Self::Holds(question) => [Some(question), None, None, None],
            Self::SamePrimitive(left, right) => {
                let [first, second] = operands(left);
                let [third, fourth] = operands(right);
                [first, second, third, fourth]
            },
        }
        .into_iter()
        .flatten()
    }

    fn satisfied(self, facts: &Facts) -> bool {
        match self {
            Self::Holds(question) => facts.holds(question.span, question.want),
            Self::SamePrimitive(left, right) => {
                (left.boolean(facts) && right.boolean(facts))
                    || left
                        .integer_type(facts)
                        .is_some_and(|left| right.integer_type(facts) == Some(left))
            },
        }
    }
}

#[derive(Default)]
pub(crate) struct Proof(Vec<Requirement>);

impl Proof {
    pub(crate) fn require(&mut self, range: TextRange, want: Want) {
        self.0.push(Requirement::Holds(Ask {
            span: span(range),
            want,
        }));
    }

    pub(crate) fn comparison(&mut self, left: &Expr, right: &Expr) -> Option<()> {
        let left = Operand::lower(left)?;
        let right = Operand::lower(right)?;
        self.0.push(Requirement::SamePrimitive(left, right));
        Some(())
    }

    pub(crate) fn boolean(&mut self, expression: Expr) -> Option<()> {
        self.boolean_within(expression, 16)
    }

    fn boolean_within(&mut self, expression: Expr, depth: usize) -> Option<()> {
        let expression = ungroup(expression)?;
        let depth = depth.checked_sub(1)?;
        if literal(&expression).is_some() {
            return Some(());
        }
        if let Expr::PathExpr(path) = &expression
            && path.path()?.as_single_name_ref().is_some()
        {
            self.require(path.syntax().text_range(), Want::Boolean);
            return Some(());
        }
        if let Some(inner) = negated(&expression) {
            return self.boolean_within(inner, depth);
        }
        let Expr::BinExpr(binary) = expression else {
            return None;
        };
        match binary.op_kind()? {
            BinaryOp::CmpOp(_) => {
                let left = ungroup(binary.lhs()?)?;
                let right = ungroup(binary.rhs()?)?;
                if self.comparison(&left, &right).is_some() {
                    return Some(());
                }
                self.boolean_within(left, depth)?;
                self.boolean_within(right, depth)
            },
            BinaryOp::LogicOp(_)
            | BinaryOp::ArithOp(ArithOp::BitAnd | ArithOp::BitOr | ArithOp::BitXor) => {
                self.boolean_within(binary.lhs()?, depth)?;
                self.boolean_within(binary.rhs()?, depth)
            },
            BinaryOp::ArithOp(_) | BinaryOp::Assignment { .. } => None,
        }
    }

    pub(crate) fn finish(
        self,
        node: &SyntaxNode,
        lint: &'static Lint<'static>,
        message: &'static str,
    ) -> Option<Site> {
        // Writes, calls and dereferences were excluded by lowering. In unsafe
        // contexts even a path could read a mutable static.
        if node.ancestors().any(|ancestor| {
            ast::BlockExpr::cast(ancestor.clone())
                .is_some_and(|block| block.unsafe_token().is_some())
                || ast::Fn::cast(ancestor).is_some_and(|function| function.unsafe_token().is_some())
        }) {
            return None;
        }
        let range = TextRange::new(
            node.children_with_tokens()
                .find(|element| !element.kind().is_trivia() && element.kind() != SyntaxKind::ATTR)?
                .text_range()
                .start(),
            node.text_range().end(),
        );
        Some(Site {
            candidate: Candidate {
                lint,
                range,
                message,
            },
            requirements: self.0,
            inversion: None,
            minimum: None,
        })
    }
}

/// A prospective finding with semantic requirements on the written operands.
pub struct Site {
    candidate: Candidate,
    requirements: Vec<Requirement>,
    inversion: Option<Box<Inversion>>,
    minimum: Option<(u64, u64)>,
}

struct Inversion {
    standard: Ask,
    inverted: String,
    negated: String,
}

impl Site {
    pub(crate) fn with_inversion(
        mut self,
        range: TextRange,
        inverted: String,
        negated: String,
    ) -> Self {
        self.inversion = Some(Box::new(Inversion {
            standard: Ask {
                span: span(range),
                want: Want::NegatablePredicate,
            },
            inverted,
            negated,
        }));
        self
    }

    #[must_use]
    pub fn inversion(&self, facts: &Facts) -> Option<&str> {
        let edit = self.inversion.as_ref()?;
        match facts.answer(edit.standard.span, edit.standard.want)? {
            whippy_evidence::Answer::Holds(true) => Some(&edit.inverted),
            whippy_evidence::Answer::Holds(false) => Some(&edit.negated),
            _ => None,
        }
    }

    pub(crate) fn at(mut self, range: TextRange) -> Self {
        self.candidate.range = range;
        self
    }

    pub(crate) fn since(mut self, node: &SyntaxNode, minimum: (u64, u64)) -> Option<Self> {
        match crate::msrv::inherited(node)? {
            crate::msrv::Msrv::Explicit(major, minor) => {
                ((u64::from(major), u64::from(minor)) >= minimum).then_some(self)
            },
            crate::msrv::Msrv::Unspecified => {
                self.minimum = Some(minimum);
                Some(self)
            },
        }
    }

    #[must_use]
    pub fn supported(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        self.minimum.is_none_or(|minimum| match configured {
            Some(value) => crate::msrv::parse(value)
                .is_some_and(|(major, minor)| (u64::from(major), u64::from(minor)) >= minimum),
            None => manifest.is_none_or(|version| version >= minimum),
        })
    }

    #[must_use]
    pub fn range(&self) -> TextRange {
        self.candidate.range
    }

    #[must_use]
    pub fn lint(&self) -> &'static Lint<'static> {
        self.candidate.lint
    }

    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.requirements
            .iter()
            .copied()
            .flat_map(Requirement::questions)
            .chain(self.inversion.iter().map(|edit| edit.standard))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Candidate {
            lint,
            range,
            message,
        } = self.candidate;
        self.requirements
            .iter()
            .all(|requirement| requirement.satisfied(facts))
            .then_some(Candidate {
                lint,
                range,
                message,
            })
    }
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

pub(crate) fn ungroup(mut expression: Expr) -> Option<Expr> {
    loop {
        if expression.attrs().next().is_some() {
            return None;
        }
        let Expr::ParenExpr(group) = expression else {
            return Some(expression);
        };
        expression = group.expr()?;
    }
}

pub(crate) fn literal(expression: &Expr) -> Option<bool> {
    let Expr::Literal(literal) = expression else {
        return None;
    };
    let LiteralKind::Bool(value) = literal.kind() else {
        return None;
    };
    Some(value)
}

pub(crate) fn negated(expression: &Expr) -> Option<Expr> {
    let Expr::PrefixExpr(prefix) = expression else {
        return None;
    };
    (prefix.op_kind() == Some(UnaryOp::Not)).then_some(())?;
    ungroup(prefix.expr()?)
}

pub(crate) fn logical(expression: &Expr) -> Option<(LogicOp, Expr, Expr)> {
    let Expr::BinExpr(binary) = expression else {
        return None;
    };
    let BinaryOp::LogicOp(operator) = binary.op_kind()? else {
        return None;
    };
    Some((operator, ungroup(binary.lhs()?)?, ungroup(binary.rhs()?)?))
}

pub(crate) fn comparison(expression: &Expr) -> Option<(CmpOp, Expr, Expr)> {
    let Expr::BinExpr(binary) = expression else {
        return None;
    };
    let BinaryOp::CmpOp(operator) = binary.op_kind()? else {
        return None;
    };
    Some((operator, ungroup(binary.lhs()?)?, ungroup(binary.rhs()?)?))
}

pub(crate) fn operand_key(expression: &Expr) -> Option<String> {
    Operand::lower(expression)?;
    Some(expression.syntax().text().to_string())
}

pub(crate) fn grouped(node: &SyntaxNode) -> SyntaxNode {
    node.ancestors()
        .skip(1)
        .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
        .last()
        .unwrap_or_else(|| node.clone())
}

pub(crate) fn is_nested_formula(node: &SyntaxNode) -> bool {
    let parent = node
        .ancestors()
        .skip(1)
        .find(|parent| !ast::ParenExpr::can_cast(parent.kind()));
    parent.and_then(Expr::cast).is_some_and(|parent| {
        matches!(&parent, Expr::BinExpr(binary) if matches!(binary.op_kind(), Some(BinaryOp::LogicOp(_))))
            || matches!(parent, Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(UnaryOp::Not))
    })
}
