use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cfg_not_test",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub fn check(meta: &ast::Meta, range: TextRange) -> Option<Candidate> {
    let ast::Meta::CfgMeta(cfg) = meta else {
        return None;
    };
    let predicate = cfg.cfg_predicate()?;
    contains_odd_test_negation(&predicate, false).then_some(Candidate {
        lint: &LINT,
        range,
        message: "code is excluded from test builds",
    })
}

pub fn inactive_ancestor(node: &ra_ap_syntax::SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ancestor.children().filter_map(ast::Attr::cast).any(|attr| {
            let Some(ast::Meta::CfgMeta(cfg)) = attr.meta() else {
                return false;
            };
            cfg.cfg_predicate().and_then(const_value) == Some(false)
        })
    })
}

fn const_value(predicate: ast::CfgPredicate) -> Option<bool> {
    match predicate {
        ast::CfgPredicate::CfgComposite(group) => {
            let operator = group.keyword()?.text().to_owned();
            let values = group
                .cfg_predicates()
                .map(const_value)
                .collect::<Option<Vec<_>>>()?;
            match operator.as_str() {
                "all" => Some(values.into_iter().all(|value| value)),
                "any" => Some(values.into_iter().any(|value| value)),
                "not" => values.first().map(|value| !value),
                _ => None,
            }
        }
        ast::CfgPredicate::CfgAtom(_) => None,
    }
}

fn contains_odd_test_negation(predicate: &ast::CfgPredicate, negated: bool) -> bool {
    match predicate {
        ast::CfgPredicate::CfgComposite(group) => match group.keyword().map(|key| key.text()) {
            Some("all" | "any") => group
                .cfg_predicates()
                .any(|nested| contains_odd_test_negation(&nested, negated)),
            Some("not") => group
                .cfg_predicates()
                .any(|nested| contains_odd_test_negation(&nested, !negated)),
            _ => false,
        },
        ast::CfgPredicate::CfgAtom(atom) => {
            atom.eq_token().is_none()
                && atom.name().is_some_and(|name| name.text() == "test")
                && negated
        }
    }
}

#[cfg(test)]
#[path = "tests/cfg_not_test.rs"]
mod tests;
