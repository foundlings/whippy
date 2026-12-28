//! A simple local binding has no directly visible mutable use.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "unused_mut",
    groups: &["unused"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let statement = ast::LetStmt::cast(node.clone())?;
    let pattern = statement.pat()?;
    let ast::Pat::IdentPat(binding) = pattern else {
        return None;
    };
    if binding.pat().is_some() {
        return None;
    }
    let mut_token = binding.mut_token()?;
    let name = binding.name()?.text().to_string();
    let block = node.ancestors().find_map(ast::BlockExpr::cast)?;
    let text = block.syntax().text().to_string();
    let end =
        usize::from(statement.syntax().text_range().end() - block.syntax().text_range().start());
    let tail = text.get(end..)?;
    if directly_mutated(tail, &name) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(mut_token.text_range().start(), mut_token.text_range().end()),
        message: "variable does not need to be mutable",
    })
}

fn directly_mutated(tail: &str, name: &str) -> bool {
    [
        format!("{name} ="),
        format!("{name} +="),
        format!("{name} -="),
        format!("{name} *="),
        format!("{name} /="),
        format!("{name} %="),
        format!("{name} &= "),
        format!("{name} |= "),
        format!("{name} ^= "),
        format!("{name} <<= "),
        format!("{name} >>= "),
        format!("&mut {name}"),
        format!("{name}."),
    ]
    .iter()
    .any(|needle| tail.contains(needle))
}

#[cfg(test)]
#[path = "tests/unused_mut.rs"]
mod tests;
