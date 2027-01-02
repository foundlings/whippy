//! Lower written map and enumerate sites during the shared file walk.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_resolved_rules::{self as rules, iterator_map_site::Site};

pub(crate) fn collect(
    node: &SyntaxNode,
    sites: &mut Vec<Site>,
    needless_for_each: &mut Vec<rules::needless_for_each::Site>,
    delayed: &mut Vec<rules::iter_overeager_cloned::Delayed>,
    candidates: &mut Vec<whippy_candidate::Candidate>,
    details: &mut std::collections::BTreeMap<usize, crate::facts::CandidateDetail>,
) {
    if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        let Some(name) = call.name_ref() else {
            return;
        };
        delayed.extend(rules::iter_overeager_cloned::Delayed::lower(&call));
        match name.text() {
            "count" => sites.extend(
                rules::infinite_iter::lower(&call)
                    .into_iter()
                    .chain(rules::iter_count::lower(&call))
                    .chain(rules::suspicious_map::lower(&call)),
            ),
            "collect" | "partition" | "max" | "max_by" | "max_by_key" | "min" | "min_by"
            | "min_by_key" | "sum" | "product" | "last" => {
                sites.extend(rules::infinite_iter::lower(&call));
            },
            "into_iter" => {
                sites.extend(rules::into_iter_on_ref::lower(&call));
                sites.extend(rules::array_into_iter::lower(&call));
                sites.extend(rules::boxed_slice_into_iter::lower(&call));
            },
            "fold" => {
                sites.extend(rules::infinite_iter::lower(&call));
                sites.extend(rules::unnecessary_fold::lower(&call));
                sites.extend(rules::manual_try_fold::lower(&call));
            },
            "take" | "skip" => {
                sites.extend(rules::iter_overeager_cloned::lower(&call));
                sites.extend(rules::iter_out_of_bounds::lower(&call));
            },
            "map" => {
                if let Some((candidate, edits)) =
                    rules::map_with_unused_argument_over_ranges::lower(&call, || {
                        whippy_syntax_rules::msrv::supports_at(node, (1, 28))
                    })
                {
                    if !edits.is_empty() {
                        details.insert(
                            candidates.len(),
                            crate::facts::CandidateDetail::MaybeIncorrectEdits(edits),
                        );
                    }
                    candidates.push(candidate);
                }
                sites.extend(rules::iter_kv_map::lower(&call));
                sites.extend(rules::map_identity::lower(&call));
                sites.extend(rules::manual_find_map::lower(&call));
                sites.extend(rules::manual_filter_map::lower(&call));
                sites.extend(rules::map_clone::lower(&call));
                sites.extend(rules::manual_inspect::lower(&call));
                sites.extend(rules::result_filter_map::lower(&call));
            },
            "map_err" => {
                sites.extend(rules::map_identity::lower(&call));
                sites.extend(rules::manual_inspect::lower(&call));
            },
            "for_each" => {
                if let Some(site) = rules::needless_for_each::Site::lower(&call) {
                    needless_for_each.push(site);
                }
                sites.extend(rules::infinite_iter::lower(&call));
                sites.extend(rules::inspect_for_each::lower(&call));
            },
            "is_some" | "is_none" => {
                sites.extend(rules::search_is_some::lower(&call));
                sites.extend(rules::search_is_some::lower_string(&call));
            },
            "filter_map" => {
                sites.extend(rules::iter_kv_map::lower(&call));
                sites.extend(rules::lines_filter_map_ok::lower(&call));
                sites.extend(rules::filter_map_identity::lower(&call));
                sites.extend(rules::unnecessary_filter_map::lower(&call));
                sites.extend(rules::filter_map_bool_then::lower(&call));
            },
            "flat_map" => {
                sites.extend(rules::iter_kv_map::lower(&call));
                sites.extend(rules::flat_map_identity::lower(&call));
                sites.extend(rules::lines_filter_map_ok::lower(&call));
            },
            "find_map" => sites.extend(rules::unnecessary_find_map::lower(&call)),
            "flatten" => {
                sites.extend(rules::map_flatten::lower(&call));
                sites.extend(rules::lines_filter_map_ok::lower(&call));
            },
            "all" | "any" => sites.extend(rules::map_all_any_identity::lower(&call)),
            _ => {},
        }
        if matches!(
            name.text(),
            "all" | "any" | "for_each" | "filter_map" | "find_map" | "flat_map" | "map"
        ) {
            sites.extend(rules::unused_enumerate_index::lower(node));
        }
    } else if ast::ForExpr::can_cast(node.kind()) {
        sites.extend(rules::unused_enumerate_index::lower(node));
        sites.extend(rules::manual_flatten::lower(node));
    }
}
