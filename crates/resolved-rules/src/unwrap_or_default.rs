use crate::extraction::{Site, ungroup};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::Want;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unwrap_or_default",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?;
    if !matches!(
        name.text(),
        "unwrap_or" | "unwrap_or_else" | "or_insert" | "or_insert_with"
    ) {
        return None;
    }
    if matches!(name.text(), "or_insert" | "or_insert_with")
        && !matches!(call.receiver()?, ast::Expr::MethodCallExpr(entry) if entry.name_ref()?.text()=="entry")
    {
        return None;
    }
    let mut arguments = call.arg_list()?.args();
    let fallback = ungroup(arguments.next()?)?;
    (arguments.next().is_none()
        && matches!(
            (name.text(), fallback),
            ("unwrap_or" | "or_insert", ast::Expr::CallExpr(_))
                | ("unwrap_or", ast::Expr::BlockExpr(_))
                | ("or_insert_with", ast::Expr::PathExpr(_))
                | (
                    "unwrap_or_else",
                    ast::Expr::PathExpr(_) | ast::Expr::ClosureExpr(_)
                )
        ))
    .then(|| {
        Site::new(
            call,
            name.syntax(),
            &LINT,
            Want::StandardDefaultFallback,
            "the fallback produces the default value",
        )
    })
}

#[must_use]
pub fn edit(
    site: &Site,
    facts: &whippy_evidence::Facts,
) -> Option<(whippy_candidate::Candidate, &'static str)> {
    use whippy_evidence::{Answer, DefaultMethod};
    let question = site.question();
    if question.want != Want::StandardDefaultFallback {
        return None;
    }
    let Answer::DefaultMethod(method) = facts.answer(question.span, question.want)? else {
        return None;
    };
    let (message, replacement) = match method {
        DefaultMethod::Insert => (
            "use of `or_insert` to construct default value",
            "or_default()",
        ),
        DefaultMethod::InsertWith => (
            "use of `or_insert_with` to construct default value",
            "or_default()",
        ),
        DefaultMethod::Unwrap => (
            "use of `unwrap_or` to construct default value",
            "unwrap_or_default()",
        ),
        DefaultMethod::UnwrapElse => (
            "use of `unwrap_or_else` to construct default value",
            "unwrap_or_default()",
        ),
    };
    Some((
        whippy_candidate::Candidate {
            lint: &LINT,
            range: site.range,
            message,
        },
        replacement,
    ))
}

#[cfg(test)]
#[path = "tests/unwrap_or_default.rs"]
mod tests;
