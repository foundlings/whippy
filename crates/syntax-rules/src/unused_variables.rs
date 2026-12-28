//! Ask about a parameter only when its spelling is absent or an identity
//! function could prove an unfulfilled expectation.
use std::collections::BTreeMap;
use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "unused_variables",
    groups: &["unused"],
    default: Level::Warn,
};

enum Use {
    Absent,
    Identity(TextRange),
}

pub struct Parameter {
    pub range: TextRange,
    usage: Use,
}

fn simple(param: &ast::Param) -> Option<ast::Name> {
    if param.attrs().next().is_some() {
        return None;
    }
    let ast::Pat::IdentPat(binding) = param.pat()? else {
        return None;
    };
    if binding.at_token().is_some()
        || binding.ref_token().is_some()
        || binding.mut_token().is_some()
        || binding.attrs().next().is_some()
    {
        return None;
    }
    binding.name()
}

fn lower(node: &SyntaxNode, text: &str) -> Option<Vec<Parameter>> {
    let function = ast::Fn::cast(node.clone())?;
    if !matches!(
        node.parent()?.kind(),
        SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST
    ) || function.abi().is_some()
    {
        return None;
    }
    let mut expectation = false;
    for attr in function.attrs() {
        match attr.simple_name().as_deref() {
            Some("expect") => expectation = true,
            Some("allow" | "warn" | "deny" | "forbid" | "doc" | "cfg" | "inline" | "must_use") => {
            },
            _ => return None,
        }
    }
    let body = function.body()?;
    let list = function.param_list()?;
    let identity = expectation && list.params().nth(1).is_none();
    let mut names = BTreeMap::new();
    for name in list.params().filter_map(|param| simple(&param)) {
        let range = name.syntax().text_range();
        let spelling = text.get(usize::from(range.start())..usize::from(range.end()))?;
        let ident = spelling.strip_prefix("r#").unwrap_or(spelling);
        if ident.starts_with('_') || !ident.is_ascii() {
            continue;
        }
        if identity && crate::spelling(body.syntax(), &["{", spelling, "}"]) {
            let attributes =
                TextRange::new(node.text_range().start(), crate::item_span(node)?.start());
            return Some(vec![Parameter {
                range,
                usage: Use::Identity(attributes),
            }]);
        }
        names.insert(ident, range);
    }
    // Walk once per body. Include macro tokens and possible format captures.
    for token in body
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
    {
        if names.is_empty() {
            return None;
        }
        if token.kind() == SyntaxKind::IDENT {
            let spelling = token.text();
            // A non-ASCII spelling can normalize to an ASCII identifier.
            if !spelling.is_ascii() {
                return None;
            }
            names.remove(spelling.strip_prefix("r#").unwrap_or(spelling));
        } else if token.kind() == SyntaxKind::STRING {
            let literal = token.text();
            if !literal.is_ascii() || literal.contains('\\') {
                return None;
            }
            names.retain(|name, _| !literal.contains(name));
        }
    }
    Some(
        names
            .into_values()
            .map(|range| Parameter {
                range,
                usage: Use::Absent,
            })
            .collect(),
    )
}

impl Parameter {
    pub fn collect(node: &SyntaxNode, text: &str, parameters: &mut Vec<Self>) {
        if ast::Fn::can_cast(node.kind())
            && let Some(found) = lower(node, text)
        {
            parameters.extend(found);
        }
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::Parameter,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (matches!(self.usage, Use::Absent) && facts.holds(self.ask().span, Want::Parameter))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "unused variable",
            })
    }

    pub(super) fn proves_read(&self, range: TextRange, facts: &Facts) -> bool {
        matches!(self.usage, Use::Identity(attrs) if attrs.contains_range(range))
            && facts.holds(self.ask().span, Want::Parameter)
    }
}

#[cfg(test)]
#[path = "tests/unused_variables.rs"]
mod tests;
