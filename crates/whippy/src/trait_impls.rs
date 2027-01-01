//! Gather related written impl checks within the existing source traversal.
use ra_ap_syntax::{AstNode, ast, ast::HasName};
use whippy_resolved_rules::{
    derive_ord_xor_partial_ord::{self, WrittenOrder},
    copy_iterator, derived_hash_with_manual_eq, from_over_into, infallible_try_from,
    non_canonical_clone_impl, non_canonical_partial_ord_impl, to_string_trait_impl,
    trait_impl::Site,
};

pub(crate) fn collect(
    implementation: &ast::Impl,
    output: &mut Vec<Site>,
    borrowed: &mut Vec<whippy_resolved_rules::iter_without_into_iter::Site>,
    conflicts: &mut Vec<whippy_resolved_rules::same_name_method::Site>,
) {
    if implementation.trait_().is_none() {
        if let Some(items) = implementation.assoc_item_list() {
            for method in items.assoc_items().filter_map(|item| match item {
                ast::AssocItem::Fn(method) => Some(method),
                ast::AssocItem::Const(_)
                | ast::AssocItem::MacroCall(_)
                | ast::AssocItem::TypeAlias(_) => None,
            }) {
                conflicts.extend(whippy_resolved_rules::same_name_method::Site::lower(
                    method.syntax(),
                ));
                borrowed.extend(whippy_resolved_rules::iter_without_into_iter::Site::lower(
                    implementation,
                    &method,
                ));
                if method.name().is_some_and(|name| name.text() == "to_string") {
                    output.extend(whippy_resolved_rules::inherent_to_string::lower(
                        implementation,
                        &method,
                    ));
                    output.extend(
                        whippy_resolved_rules::inherent_to_string_shadow_display::lower(
                            implementation,
                            &method,
                        ),
                    );
                }
            }
        }
        return;
    }
    let Some(items) = implementation.assoc_item_list() else {
        return;
    };
    if matches!(implementation.self_ty(), Some(ast::Type::RefType(_)))
        && whippy_resolved_rules::into_iter_without_iter::has_into_iter_method(implementation)
    {
        output.push(whippy_resolved_rules::into_iter_without_iter::lower(
            implementation,
        ));
    }
    if copy_iterator::has_next_method(implementation) {
        output.push(copy_iterator::lower(implementation));
    }
    for method in items.assoc_items().filter_map(|item| {
        if let ast::AssocItem::Fn(method) = item {
            Some(method)
        } else {
            None
        }
    }) {
        let Some(name) = method.name() else { continue };
        match name.text() {
            "clone" | "clone_from" => {
                output.extend(non_canonical_clone_impl::lower(implementation, &method))
            },
            "partial_cmp" => {
                output.extend(non_canonical_partial_ord_impl::lower(implementation));
                output.extend(derive_ord_xor_partial_ord::lower(
                    implementation,
                    WrittenOrder::PartialOrd,
                ));
            },
            "cmp" => output.extend(derive_ord_xor_partial_ord::lower(
                implementation,
                WrittenOrder::Ord,
            )),
            "eq" => output.extend(derived_hash_with_manual_eq::lower(implementation)),
            "to_string" => output.push(to_string_trait_impl::lower(implementation)),
            "into" if whippy_syntax_rules::msrv::supports_at(implementation.syntax(), (1, 41)) => {
                output.extend(from_over_into::lower(implementation));
            },
            "try_from" => output.push(infallible_try_from::lower(implementation)),
            _ => {},
        }
    }
}

pub(crate) fn active(item: &crate::source_policy::Active<'_>, site: &Site) -> bool {
    item.includes(site.owner)
        && site
            .required_allow
            .is_none_or(|other| !item.enabled(site.active_range(), other))
}

pub(crate) fn findings<'a>(
    root: &std::path::Path,
    item: &crate::source_policy::Active<'a>,
    observations: &crate::methods::Observations,
) -> Vec<whippy_resolved_rules::trait_impl::Finding<'a>> {
    let Ok(relative) = item.source.physical.strip_prefix(root) else {
        return Vec::new();
    };
    let Some(facts) = observations.get(relative, item.unit()) else {
        return Vec::new();
    };
    item.source.facts.trait_impls.iter()
        .filter(|site| active(item, site))
        .filter_map(|site| site.check(facts))
        .filter_map(|finding| {
            if let Some(companion) = finding.companion {
                use whippy_levels::Level;
                use whippy_scopes::Decision;
                if !item.includes(companion)
                    || !matches!(
                        item.context.record(companion, &item.package.levels, finding.candidate.lint),
                        Decision::Set(level) if level != Level::Allow
                    )
                {
                    return None;
                }
            }
            Some(finding)
        })
        .collect()
}
