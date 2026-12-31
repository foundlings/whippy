use ra_ap_syntax::{TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cfg_not_test",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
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

fn contains_odd_test_negation(predicate: &ast::CfgPredicate, negated: bool) -> bool {
    match predicate {
        ast::CfgPredicate::CfgComposite(group) => {
            match group
                .keyword()
                .as_ref()
                .map(ra_ap_syntax::SyntaxToken::text)
            {
                Some("all" | "any") => group
                    .cfg_predicates()
                    .any(|nested| contains_odd_test_negation(&nested, negated)),
                Some("not") => group
                    .cfg_predicates()
                    .any(|nested| contains_odd_test_negation(&nested, !negated)),
                _ => false,
            }
        },
        ast::CfgPredicate::CfgAtom(atom) => {
            atom.eq_token().is_none()
                && atom.ident_token().is_some_and(|name| name.text() == "test")
                && negated
        },
    }
}

#[cfg(test)]
#[path = "tests/cfg_not_test.rs"]
mod tests;
