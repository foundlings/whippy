//! Report a simple uninitialized local assigned by every branch of a following conditional.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_late_init",
    groups: &["clippy::default", "clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let local = ast::LetStmt::cast(node.clone())?;
    if local.initializer().is_some() || local.ty().is_some() {
        return None;
    }
    let pattern = local.pat()?;
    let ast::Pat::IdentPat(binding) = pattern else {
        return None;
    };
    let name = binding.name()?.text().to_string();
    let block = node.ancestors().find_map(ast::BlockExpr::cast)?;
    let block_text = block.syntax().text().to_string();
    let local_text = local.syntax().text().to_string();
    let text = block_text
        .split_once(&local_text)?
        .1
        .trim_start()
        .trim_start_matches(';')
        .trim_start();
    if text.starts_with(&format!("{name} =")) {
        return Some(Candidate {
            lint: &LINT,
            range: local.syntax().text_range(),
            message: "unneeded late initialization",
        });
    }
    if !(text.starts_with("if ") || text.starts_with("match ")) {
        return None;
    }
    let occurrences = text.matches(&format!("{name} =")).count();
    if occurrences != 2 || text.contains("return") || text.contains("break") {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: local.syntax().text_range(),
        message: "unneeded late initialization",
    })
}

#[cfg(test)]
#[path = "tests/needless_late_init.rs"]
mod tests;
