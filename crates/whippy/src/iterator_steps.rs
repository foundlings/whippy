use crate::source_policy::Active;
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_resolved_rules::{
    filter_next, for_unbounded_range, iter_next_loop, iter_nth, iter_nth_zero, iter_skip_next,
    iter_skip_zero, iterator_step_by_zero, iterator_steps::Site, while_let_on_iterator,
};

pub(crate) fn lower(node: &SyntaxNode, sites: &mut Vec<Site>) {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only iterator syntax can produce a candidate"
    )]
    match node.kind() {
        SyntaxKind::METHOD_CALL_EXPR => {
            let Some(call) = ast::MethodCallExpr::cast(node.clone()) else {
                return;
            };
            let Some(name) = call.name_ref() else {
                return;
            };
            match name.text() {
                "map" | "for_each" | "all" | "any" => sites.extend(
                    whippy_resolved_rules::redundant_iter_cloned::lower_read_callback(&call),
                ),
                "count" => sites.extend(whippy_resolved_rules::redundant_iter_cloned::lower(&call)),
                "skip" => sites.extend(iter_skip_zero::lower(&call)),
                "step_by" => sites.extend(iterator_step_by_zero::lower(&call)),
                "nth" => {
                    sites.extend(iter_nth_zero::lower(&call));
                    sites.extend(iter_nth::lower(&call));
                },
                "next" => {
                    sites.extend(iter_skip_next::lower(&call));
                    sites.extend(filter_next::lower(&call));
                    sites.extend(whippy_resolved_rules::iter_next_slice::lower(&call));
                    sites.extend(whippy_resolved_rules::manual_next_back::lower(&call));
                    sites.extend(whippy_resolved_rules::skip_while_next::lower(&call));
                },
                "last" => sites.extend(whippy_resolved_rules::double_ended_iterator_last::lower(
                    &call,
                )),
                "peek" => sites.extend(whippy_resolved_rules::by_ref_peekable_peek::lower(&call)),
                "next_back" => sites.extend(filter_next::lower(&call)),
                _ => {},
            }
        },
        SyntaxKind::FOR_EXPR => {
            if let Some(expression) = ast::ForExpr::cast(node.clone()) {
                sites.extend(iter_next_loop::lower(&expression));
                sites.extend(for_unbounded_range::lower(&expression));
            }
        },
        SyntaxKind::WHILE_EXPR => {
            if let Some(expression) = ast::WhileExpr::cast(node.clone()) {
                sites.extend(while_let_on_iterator::lower(&expression));
            }
        },
        _ => {},
    }
}

pub(crate) fn asks<'a>(active: &'a Active<'_>, every: bool) -> impl Iterator<Item = Ask> + 'a {
    active
        .source
        .facts
        .iterator_steps
        .iter()
        .filter(move |site| every || active.enabled(site.range, site.lint))
        .map(Site::question)
}

pub(crate) fn candidates<'a>(
    active: &'a Active<'_>,
    facts: &'a Facts,
) -> impl Iterator<Item = Candidate> + 'a {
    active
        .source
        .facts
        .iterator_steps
        .iter()
        .filter(move |site| active.enabled(site.range, site.lint))
        .filter_map(move |site| site.check(facts))
}
