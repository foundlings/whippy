use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::non_minimal_cfg",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(meta: &ast::Meta, candidates: &mut Vec<Candidate>) {
    if let ast::Meta::CfgMeta(cfg) = meta
        && let Some(predicate) = cfg.cfg_predicate()
    {
        visit(&predicate, candidates);
    }
}

fn visit(predicate: &ast::CfgPredicate, candidates: &mut Vec<Candidate>) {
    let ast::CfgPredicate::CfgComposite(group) = predicate else {
        return;
    };
    let Some(operator) = group.keyword() else {
        return;
    };
    if !matches!(operator.text(), "all" | "any") {
        return;
    }
    let count = group
        .cfg_predicates()
        .inspect(|predicate| visit(predicate, candidates))
        .count();
    let message = match count {
        0 if operator.text() == "all" => "unneeded sub `cfg` when there is no condition",
        1 => "unneeded sub `cfg` when there is only one condition",
        _ => return,
    };
    candidates.push(Candidate {
        lint: &LINT,
        range: group.syntax().text_range(),
        message,
    });
}

#[cfg(test)]
#[path = "tests/non_minimal_cfg.rs"]
mod tests;
