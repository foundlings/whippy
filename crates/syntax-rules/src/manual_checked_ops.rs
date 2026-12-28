use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_checked_ops",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let branch = ast::IfExpr::cast(node.clone())?;
    let condition = branch.condition()?;
    let text = condition.syntax().text().to_string().replace(' ', "");
    let (name, alternative) = if let Some((name, _)) = text.split_once("!=0") {
        (name, ast::ElseBranch::Block(branch.then_branch()?))
    } else if let Some((name, _)) = text.split_once(">0") {
        (name, ast::ElseBranch::Block(branch.then_branch()?))
    } else if let Some((name, _)) = text.split_once("==0") {
        (name, branch.else_branch()?)
    } else {
        return None;
    };
    let ast::ElseBranch::Block(block) = alternative else {
        return None;
    };
    let body = block.syntax().text().to_string().replace(' ', "");
    let source = node
        .ancestors()
        .find_map(ast::Fn::cast)?
        .syntax()
        .text()
        .to_string();
    let name = name.trim();
    let unsigned = ["u8", "u16", "u32", "u64", "u128", "usize"]
        .iter()
        .any(|ty| {
            source.contains(&format!("{name}: {ty}"))
                || ["u8", "u16", "u32", "u64", "u128", "usize"]
                    .iter()
                    .any(|suffix| source.contains(&format!("let mut {name} = 5{suffix}")))
        });
    let first_use = body.find(name);
    let division = body.find(&format!("/{name}"));
    let assignment = body.find(&format!("/={name}"));
    let used_first = division.is_some_and(|offset| first_use == offset.checked_add(1))
        || assignment.is_some_and(|offset| first_use == offset.checked_add(2));
    (unsigned && used_first).then_some(Candidate {
        lint: &LINT,
        range: condition.syntax().text_range(),
        message: "manual checked division",
    })
}

#[cfg(test)]
#[path = "tests/manual_checked_ops.rs"]
mod tests;
