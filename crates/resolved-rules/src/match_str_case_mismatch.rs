use crate::string_sites::{fact, range, Site};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::match_str_case_mismatch",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let matching = ast::MatchExpr::cast(node.clone())?;
    let scrutinee = matching.expr()?;
    let conversion = scrutinee.syntax().descendants().find_map(|descendant| {
        let call = ast::MethodCallExpr::cast(descendant)?;
        matches!(
            call.name_ref()?.text(),
            "to_lowercase" | "to_ascii_lowercase" | "to_uppercase" | "to_ascii_uppercase"
        )
        .then_some(call)
    })?;
    let method_name = conversion.name_ref()?.text().to_string();
    let expected_lower = method_name.ends_with("lowercase");
    for arm in matching.match_arm_list()?.arms() {
        let ast::Pat::LiteralPat(pattern) = arm.pat()? else {
            continue;
        };
        let literal = pattern.literal()?;
        let ast::LiteralKind::String(string) = literal.kind() else {
            continue;
        };
        let value = string.value().ok()?;
        let changed = if method_name.starts_with("to_ascii_") {
            if expected_lower {
                value.to_ascii_lowercase()
            } else {
                value.to_ascii_uppercase()
            }
        } else if expected_lower {
            value.to_lowercase()
        } else {
            value.to_uppercase()
        };
        if value != changed {
            return Some(Site::new(
                &LINT,
                range(&pattern),
                "match arm string literal differs in case from the scrutinee",
                [fact(&conversion, StringFact::StringOrStrMethod)],
            ));
        }
    }
    None
}

#[cfg(test)]
#[path = "tests/match_str_case_mismatch.rs"]
mod tests;
