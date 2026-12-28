//! Calls whose written receiver is a directly typed box of a trait object.
use ra_ap_syntax::{AstNode, SyntaxNode, ast::{self, HasName}};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::type_id_on_box", groups: &["clippy::default", "clippy::suspicious", "clippy::all"], default: Level::Warn };

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "type_id" { return None; }
    let receiver = call.receiver()?;
    let name = receiver.syntax().text().to_string();
    if name.contains('.') || name.contains('*') || name.contains("Box::") { return None; }
    let root = node.ancestors().last()?;
    let direct_box_trait_object = root.descendants().filter_map(ast::LetStmt::cast).any(|statement| {
        let text = statement.syntax().text().to_string().replace("&Box<dyn ", "Box<dyn ");
        text.contains(&format!("{name}: Box<dyn "))
    });
    direct_box_trait_object.then_some(Candidate { lint: &LINT, range: node.text_range(), message: "calling `.type_id()` on a boxed trait object reports the box type" })
}

#[cfg(test)]
#[path = "tests/type_id_on_box.rs"]
mod tests;
