use ra_ap_syntax::{AstNode, SyntaxKind, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ip_constant",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AddressFamily {
    V4,
    V6,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AddressConstant {
    Localhost,
    Unspecified,
    Broadcast,
}

pub struct Site {
    range: TextRange,
    type_range: TextRange,
    family: AddressFamily,
    constant: AddressConstant,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let path = ast::PathExpr::cast(call.expr()?.syntax().clone())?.path()?;
        if path.segment()?.name_ref()?.text() != "new" {
            return None;
        }
        let owner = path.qualifier()?;
        let family = match owner.segment()?.name_ref()?.text().as_str() {
            "Ipv4Addr" => AddressFamily::V4,
            "Ipv6Addr" => AddressFamily::V6,
            _ => return None,
        };
        let arguments = call.arg_list()?.args().collect::<Vec<_>>();
        let values = arguments
            .iter()
            .map(literal_byte)
            .collect::<Option<Vec<_>>>()?;
        let constant = match (family, values.as_slice()) {
            (AddressFamily::V4, [127, 0, 0, 1])
            | (AddressFamily::V6, [0, 0, 0, 0, 0, 0, 0, 1]) => AddressConstant::Localhost,
            (AddressFamily::V4, [0, 0, 0, 0])
            | (AddressFamily::V6, [0, 0, 0, 0, 0, 0, 0, 0]) => AddressConstant::Unspecified,
            (AddressFamily::V4, [255, 255, 255, 255]) => AddressConstant::Broadcast,
            _ => return None,
        };
        Some(Self {
            range: node.text_range(),
            type_range: owner.syntax().text_range(),
            family,
            constant,
        })
    }

    #[must_use]
    pub fn question(&self) -> whippy_evidence::Ask {
        crate::ask(self.type_range, Want::BuiltinTypePath)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let path = facts.listed_for(self.question())?;
        let resolves_to_standard_type = match self.family {
            AddressFamily::V4 => matches!(path, "std::net::Ipv4Addr" | "core::net::Ipv4Addr"),
            AddressFamily::V6 => matches!(path, "std::net::Ipv6Addr" | "core::net::Ipv6Addr"),
        };
        if !resolves_to_standard_type {
            return None;
        }
        let message = match self.constant {
            AddressConstant::Localhost
            | AddressConstant::Unspecified
            | AddressConstant::Broadcast => "hand-coded well-known IP address",
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

fn literal_byte(expression: &ast::Expr) -> Option<u8> {
    let literal = ast::Literal::cast(expression.syntax().clone())?;
    if literal.syntax().kind() != SyntaxKind::INT_NUMBER {
        return None;
    }
    let text = literal.syntax().text().to_string();
    let digits = text
        .split_once(['u', 'i'])
        .map_or(text.as_str(), |(digits, _)| digits);
    if digits.starts_with("0x") || digits.starts_with("0o") || digits.starts_with("0b") {
        return None;
    }
    digits.replace('_', "").parse().ok()
}

#[cfg(test)]
#[path = "tests/ip_constant.rs"]
mod tests;
