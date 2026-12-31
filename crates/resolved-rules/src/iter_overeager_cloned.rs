use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_overeager_cloned",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::one_of(call, &["take", "skip"])?;
    let ast::Expr::MethodCallExpr(cloned) = crate::iterator_map_site::bare(call.receiver()?)?
    else {
        return None;
    };
    (cloned.name_ref()?.text() == "cloned").then_some(())?;
    Some(Site::new(
        method.expression(),
        call.syntax().text_range(),
        IteratorMap::EagerClone,
        &LINT,
        "unnecessarily eager cloning of iterator items",
    ))
}

pub struct Delayed {
    pub site: Site,
    pub edit: crate::SourceEdit,
}

impl Delayed {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        let name = call.name_ref()?;
        let adapter = name.text();
        if !matches!(
            adapter,
            "last" | "next" | "nth" | "flatten" | "filter" | "find"
        ) {
            return None;
        }
        let ast::Expr::MethodCallExpr(cloned) = call.receiver()? else {
            return None;
        };
        if cloned.name_ref()?.text() != "cloned" || cloned.arg_list()?.args().next().is_some() {
            return None;
        }
        let input = cloned.receiver()?;
        let full = call.syntax().text_range();
        let range = TextRange::new(input.syntax().text_range().end(), full.end());
        let replacement = if matches!(adapter, "filter" | "find") {
            let predicate = Method::named(call, adapter)?.argument()?;
            let adjusted = if let ast::Expr::ClosureExpr(closure) = predicate {
                let bar = closure.param_list()?.pipe_token()?;
                let position = usize::from(
                    bar.text_range()
                        .end()
                        .checked_sub(closure.syntax().text_range().start())?,
                );
                let mut text = closure.to_string();
                text.insert(position, '&');
                text
            } else {
                format!("|&x| {predicate}(x)")
            };
            format!(".{adapter}({adjusted}).cloned()")
        } else {
            let suffix = TextRange::new(cloned.syntax().text_range().end(), full.end())
                .checked_sub(full.start())?;
            format!("{}.cloned()", call.syntax().text().slice(suffix))
        };
        Some(Self {
            site: Site::new(
                full,
                full,
                IteratorMap::EagerClone,
                &LINT,
                "unnecessarily eager cloning of iterator items",
            ),
            edit: crate::SourceEdit { range, replacement },
        })
    }
}

#[cfg(test)]
#[path = "tests/iter_overeager_cloned.rs"]
mod tests;
