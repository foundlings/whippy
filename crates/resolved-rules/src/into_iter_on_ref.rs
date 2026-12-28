use crate::extraction::ungroup;
use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::into_iter_on_ref",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "into_iter" {
        return None;
    }
    let mut receiver = ungroup(call.receiver()?)?;
    let mut borrowed = false;
    if let ast::Expr::PathExpr(path) = &receiver {
        let name = path.path()?.syntax().text().to_string();
        borrowed = call
            .syntax()
            .ancestors()
            .find_map(ast::Fn::cast)
            .is_some_and(|function| {
                function.param_list().is_some_and(|params| {
                    params.params().any(|parameter| {
                        parameter
                            .pat()
                            .is_some_and(|pattern| pattern.syntax().text().to_string() == name)
                            && parameter
                                .ty()
                                .is_some_and(|ty| ty.syntax().text().to_string().starts_with('&'))
                    })
                })
            });
    }
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only written borrows are peeled"
        )]
        match receiver {
            ast::Expr::RefExpr(reference) => {
                borrowed = true;
                receiver = ungroup(reference.expr()?)?;
            },
            _ => break,
        }
    }
    borrowed.then_some(Candidate {
        lint: &LINT,
        range: call.name_ref()?.syntax().text_range(),
        message: "`into_iter` called on a reference",
    })
}

#[cfg(test)]
#[path = "tests/into_iter_on_ref.rs"]
mod tests;
