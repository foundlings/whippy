use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_resolved_rules::{
    bind_instead_of_map, map_or_identity, option_filter_map, option_map_or_none,
    option_transform::Site, option_zip_none, or_then_unwrap, result_map_or_into_option,
    some_filter, unnecessary_map_on_constructor, unnecessary_map_or,
    unnecessary_option_map_or_else, unnecessary_result_map_or_else, unnecessary_lazy_evaluations,
    unnecessary_map_or_bool, option_as_ref_deref, obfuscated_if_else, manual_option_zip,
    manual_option_as_slice, expect_fun_call,
};

pub(super) fn collect(
    node: &SyntaxNode,
    sites: &mut Vec<Site>,
    projections: &mut std::collections::HashMap<
        ra_ap_syntax::TextRange,
        option_as_ref_deref::Projection,
    >,
) {
    let Some(call) = ast::MethodCallExpr::cast(node.clone()) else {
        sites.extend(option_zip_none::lower(node));
        return;
    };
    let Some(method) = call.name_ref() else {
        return;
    };
    match method.text() {
        "and_then" | "or_else" => {
            sites.extend(bind_instead_of_map::lower(&call));
            sites.extend(manual_option_zip::lower(&call));
            sites.extend(unnecessary_lazy_evaluations::lower(&call));
        },
        "map_or" => {
            sites.extend(map_or_identity::lower(&call));
            sites.extend(option_map_or_none::lower(&call));
            sites.extend(result_map_or_into_option::lower(&call));
            sites.extend(unnecessary_map_or::lower(&call));
            sites.extend(unnecessary_map_or_bool::lower(&call));
            if whippy_syntax_rules::msrv::supports_at(call.syntax(), (1, 75)) {
                sites.extend(manual_option_as_slice::lower(&call));
            }
        },
        "map_or_else" => {
            sites.extend(result_map_or_into_option::lower(&call));
            sites.extend(unnecessary_option_map_or_else::lower(&call));
            sites.extend(unnecessary_result_map_or_else::lower(&call));
            sites.extend(unnecessary_map_or_bool::lower(&call));
        },
        "map" => {
            sites.extend(option_filter_map::lower(&call));
            sites.extend(unnecessary_map_on_constructor::lower(&call));
            if let Some((site, edit)) = option_as_ref_deref::lower(&call) {
                projections.insert(site.range, edit);
                sites.push(site);
            }
        },
        "unwrap_or_else" | "ok_or_else" | "get_or_insert_with" => {
            sites.extend(unnecessary_lazy_evaluations::lower(&call));
        },
        "then" if whippy_syntax_rules::msrv::supports_at(node, (1, 62)) => {
            sites.extend(unnecessary_lazy_evaluations::lower(&call));
        },
        "expect" => sites.extend(expect_fun_call::lower(&call)),
        "unwrap_or" => sites.extend(obfuscated_if_else::lower(&call)),
        "unwrap_or_default" => {
            sites.extend(obfuscated_if_else::lower(&call));
            sites.extend(whippy_resolved_rules::manual_is_variant_and::lower(&call));
        },
        "is_some" | "is_none" | "is_some_and" => {
            sites.extend(whippy_resolved_rules::manual_is_variant_and::predicate_chain(&call));
            if method.text() == "is_none" {
                sites.extend(
                    whippy_resolved_rules::manual_is_variant_and::predicate_disjunction(&call),
                );
            }
        },
        "map_err" => sites.extend(unnecessary_map_on_constructor::lower(&call)),
        "unwrap" => sites.extend(or_then_unwrap::lower(&call)),
        "zip" => sites.extend(option_zip_none::lower(node)),
        "filter" if whippy_syntax_rules::msrv::supports_at(node, (1, 62)) => {
            sites.extend(some_filter::lower(&call));
        },
        _ => {},
    }
}
