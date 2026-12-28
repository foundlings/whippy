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
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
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

    #[must_use]
    pub fn minimum(self) -> (u32, u32) {
        match self.method {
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
            }) if matches!(path.as_str(), "num::nonzero::NonZero" | "num::NonZero") && name == "get"
        );
        if !standard_nonzero {
            return None;
        }
        let Type::Integer(before) = facts.type_of(self.get_type.span)? else {
            return None;
        };
        let after = facts.type_of(self.outer_type.span)?;
        let count = matches!(after, Type::Integer(name) if name == "u32");
        let same_output = match self.method {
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
