use ra_ap_syntax::{
    SyntaxNode,
    ast::{self, HasAttrs},
    AstNode,
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

static LINT: Lint<'static> = Lint {
    name: "unreachable_patterns",
    groups: &["unused"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    if !ast::MatchArmList::can_cast(node.kind()) {
        return;
    }
    let Some(arms) = ast::MatchArmList::cast(node.clone()) else {
        return;
    };
    let mut covered = std::collections::HashSet::new();
    for arm in arms.arms() {
        let Some(ast::Pat::LiteralPat(pattern)) = arm.pat() else {
            continue;
        };
        let spelling = pattern.syntax().text().to_string();
        if covered.contains(&spelling) {
            candidates.push(Candidate {
                lint: &LINT,
                range: pattern.syntax().text_range(),
                message: "unreachable pattern",
            });
        } else if arm.guard().is_none() && arm.attrs().next().is_none() {
            covered.insert(spelling);
        }
    }
}

#[cfg(test)]
#[path = "tests/unreachable_patterns.rs"]
mod tests;
