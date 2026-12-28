//! Detect empty waits on directly written standard atomic operations.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::{HasLoopBody, HasName}};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::missing_spin_loop", groups: &["clippy::perf", "clippy::default"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let loop_expr = ast::WhileExpr::cast(node.clone())?;
    let condition = loop_expr.condition()?.syntax().text().to_string();
    let function = node.ancestors().find_map(ast::Fn::cast)?;
    let atomic_type = ["std::sync::atomic::AtomicBool", "core::sync::atomic::AtomicBool",
        "std::sync::atomic::AtomicUsize", "core::sync::atomic::AtomicUsize"];
    let recognized = function.param_list()?.params().any(|parameter| {
        let Some(pattern) = parameter.pat().and_then(|pat| ast::IdentPat::cast(pat.syntax().clone())) else { return false; };
        let Some(name) = pattern.name() else { return false; };
        let Some(ty) = parameter.ty() else { return false; };
        atomic_type.iter().any(|path| ty.syntax().text().to_string() == *path)
            && condition.contains(&format!("{}.", name.text()))
    });
    if !recognized { return None; }
    if ![".load(", ".compare_exchange(", ".compare_exchange_weak("].iter().any(|method| condition.contains(method)) { return None; }
    let body = loop_expr.loop_body()?;
    let list = body.stmt_list()?;
    if list.statements().next().is_some() || list.tail_expr().is_some() { return None; }
    Some(Candidate { lint: &LINT, range: body.syntax().text_range(), message: "busy-waiting loop should at least have a spin loop hint" })
}

#[cfg(test)]
#[path = "tests/missing_spin_loop.rs"]
mod tests;
