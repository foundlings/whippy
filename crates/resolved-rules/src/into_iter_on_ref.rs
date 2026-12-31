use crate::extraction::ungroup;
use ra_ap_syntax::{AstNode, ast};
use crate::iterator_map_site::Site;
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::into_iter_on_ref",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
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
    while let ast::Expr::RefExpr(reference) = receiver {
        borrowed = true;
        receiver = ungroup(reference.expr()?)?;
    }
    // Constructor receivers such as Path::new and Rc::from need typed worker evidence.
    (borrowed || matches!(receiver, ast::Expr::CallExpr(_))).then_some(Site::new(
        call.syntax().text_range(),
        call.name_ref()?.syntax().text_range(),
        IteratorMap::BorrowedIntoIter,
        &LINT,
        "`into_iter` called on a reference",
    ))
}

#[cfg(test)]
#[path = "tests/into_iter_on_ref.rs"]
mod tests;
