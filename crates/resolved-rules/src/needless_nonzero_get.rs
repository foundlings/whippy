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
enum Method {
    LeadingZeros,
    TrailingZeros,
    IsPowerOfTwo,
    Ilog2,
    Ilog10,
    IsPositive,
    IsNegative,
    ReverseBits,
    SwapBytes,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let outer = ast::MethodCallExpr::cast(node.clone())?;
        let method_name_node = outer.name_ref()?;
        let method_name = method_name_node.text();
        if !matches!(
            method_name,
            "leading_zeros"
                | "trailing_zeros"
                | "is_power_of_two"
                | "ilog2"
                | "ilog10"
                | "is_positive"
                | "is_negative"
                | "reverse_bits"
                | "swap_bytes"
        ) || outer.arg_list()?.args().next().is_some()
        {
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
        let method = match method_name {
            "leading_zeros" => Method::LeadingZeros,
            "trailing_zeros" => Method::TrailingZeros,
            "is_power_of_two" => Method::IsPowerOfTwo,
            "ilog2" => Method::Ilog2,
            "ilog10" => Method::Ilog10,
            "is_positive" => Method::IsPositive,
            "is_negative" => Method::IsNegative,
            "reverse_bits" => Method::ReverseBits,
            "swap_bytes" => Method::SwapBytes,
            _ => return None,
        };
        Some(Self {
            range: get_name.syntax().text_range(),
            get_definition: crate::ask(get_range, Want::Definition),
            get_type: crate::ask(get_range, Want::Type),
            outer_type: crate::ask(node.text_range(), Want::Type),
            method,
        })
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 3] {
        [self.get_definition, self.get_type, self.outer_type]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let standard_nonzero = matches!(
            facts.definition(self.get_definition.span),
            Some(Definition::Method {
                owner: Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
                name,
            }) if path.starts_with("num::NonZero") && name == "get"
        );
        if !standard_nonzero {
            return None;
        }
        let before = facts.type_of(self.get_type.span)?;
        let after = facts.type_of(self.outer_type.span)?;
        let same_output = match self.method {
            Method::LeadingZeros | Method::TrailingZeros | Method::Ilog2 | Method::Ilog10 => {
                after == &Type::Integer("u32".to_owned())
            },
            Method::IsPowerOfTwo | Method::IsPositive | Method::IsNegative => {
                matches!(after, Type::Other)
            },
            Method::ReverseBits | Method::SwapBytes => {
                matches!((before, after), (Type::Integer(left), Type::Integer(right)) if left == right)
            },
            _ => false,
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
