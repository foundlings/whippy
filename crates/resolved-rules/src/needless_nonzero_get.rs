use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_nonzero_get",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    get_definition: Ask,
    get_type: Ask,
    outer_type: Ask,
    method: Method,
}

#[derive(Clone, Copy)]
pub enum Removal {
    Machine(TextRange),
    Review(TextRange),
}

#[derive(Clone, Copy)]
enum Operator {
    Divide,
    Remainder,
    DivideAssign,
    RemainderAssign,
}

#[derive(Clone, Copy)]
enum Method {
    Operator(Operator, Removal, crate::written_msrv::Msrv),
    LeadingZeros,
    TrailingZeros,
    IsPowerOfTwo,
    Ilog2,
    Ilog10,
    IsPositive,
    IsNegative,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(binary) = ast::BinExpr::cast(node.clone()) {
            return Self::operator(&binary);
        }
        let outer = ast::MethodCallExpr::cast(node.clone())?;
        let method_name_node = outer.name_ref()?;
        let method_name = method_name_node.text();
        let method = match method_name {
            "leading_zeros" => Method::LeadingZeros,
            "trailing_zeros" => Method::TrailingZeros,
            "is_power_of_two" => Method::IsPowerOfTwo,
            "ilog2" => Method::Ilog2,
            "ilog10" => Method::Ilog10,
            "is_positive" => Method::IsPositive,
            "is_negative" => Method::IsNegative,
            _ => return None,
        };
        if outer.arg_list()?.args().next().is_some() {
            return None;
        }
        let receiver = outer.receiver()?;
        let ast::Expr::MethodCallExpr(get) = receiver else {
            return None;
        };
        if get.name_ref()?.text() != "get"
            || get.arg_list()?.args().next().is_some()
            || node
                .descendants()
                .any(|child| ast::MacroCall::can_cast(child.kind()))
        {
            return None;
        }
        let get_name = get.name_ref()?;
        let get_range = get.syntax().text_range();
        Some(Self {
            range: get_name.syntax().text_range(),
            get_definition: crate::ask(get_range, Want::Definition),
            get_type: crate::ask(get_range, Want::Type),
            outer_type: crate::ask(node.text_range(), Want::Type),
            method,
        })
    }

    fn operator(binary: &ast::BinExpr) -> Option<Self> {
        use ast::{BinaryOp, ArithOp};
        let operation = match binary.op_kind()? {
            BinaryOp::ArithOp(ArithOp::Div) => Operator::Divide,
            BinaryOp::ArithOp(ArithOp::Rem) => Operator::Remainder,
            BinaryOp::Assignment {
                op: Some(ArithOp::Div),
            } => Operator::DivideAssign,
            BinaryOp::Assignment {
                op: Some(ArithOp::Rem),
            } => Operator::RemainderAssign,
            BinaryOp::LogicOp(_)
            | BinaryOp::ArithOp(_)
            | BinaryOp::CmpOp(_)
            | BinaryOp::Assignment { .. } => return None,
        };
        let ast::Expr::MethodCallExpr(get) = binary.rhs()? else {
            return None;
        };
        let name = get.name_ref()?;
        if name.text() != "get"
            || get.arg_list()?.args().next().is_some()
            || crate::saturating_guard::in_constant_context(binary.syntax())
        {
            return None;
        }
        let receiver = get.receiver()?.syntax().text_range();
        let call = get.syntax().text_range();
        let range = TextRange::new(receiver.end(), call.end());
        let edit = if get.syntax().descendants_with_tokens().any(|token| {
            token.kind() == ra_ap_syntax::SyntaxKind::COMMENT
                && range.contains_range(token.text_range())
        }) {
            Removal::Review(range)
        } else {
            Removal::Machine(range)
        };
        Some(Self {
            range: name.syntax().text_range(),
            get_definition: crate::ask(call, Want::Definition),
            get_type: crate::ask(receiver, Want::Type),
            outer_type: crate::ask(binary.lhs()?.syntax().text_range(), Want::Type),
            method: Method::Operator(
                operation,
                edit,
                crate::written_msrv::inherited(binary.syntax())?,
            ),
        })
    }

    #[must_use]
    pub fn minimum(self) -> (u32, u32) {
        match self.method {
            Method::Operator(Operator::Divide | Operator::Remainder, ..) => (1, 51),
            Method::Operator(Operator::DivideAssign | Operator::RemainderAssign, ..) => (1, 79),
            Method::LeadingZeros | Method::TrailingZeros => (1, 53),
            Method::IsPowerOfTwo => (1, 59),
            Method::Ilog2 | Method::Ilog10 => (1, 67),
            Method::IsPositive | Method::IsNegative => (1, 71),
        }
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 3] {
        [self.get_definition, self.get_type, self.outer_type]
    }

    fn standard(self, facts: &Facts) -> bool {
        matches!(
            facts.definition(self.get_definition.span),
            Some(Definition::Method {
                owner: Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
                name,
            }) if matches!(path.as_str(), "num::nonzero::NonZero" | "num::NonZero") && name == "get"
        )
    }

    #[must_use]
    pub fn operator_edit(
        self,
        facts: &Facts,
        config: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<(Candidate, Removal)> {
        use crate::written_msrv::{Msrv, parse};
        let Method::Operator(op, edit, version) = self.method else {
            return None;
        };
        let minimum = self.minimum();
        let supported = match (version, config) {
            (Msrv::Explicit(a, b), _) => (a, b) >= minimum,
            (_, Some(text)) => parse(text)? >= minimum,
            (_, None) => manifest.is_none_or(|v| v >= (minimum.0.into(), minimum.1.into())),
        };
        if !supported || !self.standard(facts) {
            return None;
        }
        let Type::Adt {
            origin: Origin::Builtin,
            path,
            arguments,
        } = facts.type_of(self.get_type.span)?
        else {
            return None;
        };
        let [Type::Integer(inner)] = arguments.as_slice() else {
            return None;
        };
        if !matches!(path.as_str(), "num::nonzero::NonZero" | "num::NonZero")
            || !inner.starts_with('u')
            || !matches!(facts.type_of(self.outer_type.span)?, Type::Integer(lhs) if lhs == inner)
        {
            return None;
        }
        let message = match op {
            Operator::Divide => "unnecessary `get` before `/`",
            Operator::Remainder => "unnecessary `get` before `%`",
            Operator::DivideAssign => "unnecessary `get` before `/=`",
            Operator::RemainderAssign => "unnecessary `get` before `%=`",
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message,
            },
            edit,
        ))
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        if !self.standard(facts) {
            return None;
        }
        let Type::Integer(before) = facts.type_of(self.get_type.span)? else {
            return None;
        };
        let after = facts.type_of(self.outer_type.span)?;
        let count = matches!(after, Type::Integer(name) if name == "u32");
        let same_output = match self.method {
            Method::Operator(..) => return None,
            Method::LeadingZeros | Method::TrailingZeros => count,
            Method::Ilog2 | Method::Ilog10 => before.starts_with('u') && count,
            Method::IsPowerOfTwo => before.starts_with('u') && matches!(after, Type::Other),
            Method::IsPositive | Method::IsNegative => {
                before.starts_with('i') && matches!(after, Type::Other)
            },
        };
        same_output.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "unnecessary `get` before an integer method",
        })
    }
}

#[cfg(test)]
#[path = "tests/needless_nonzero_get.rs"]
mod tests;
