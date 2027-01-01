use ra_ap_syntax::{SyntaxKind, SyntaxNode};
use whippy_evidence::Ask;
use whippy_resolved_rules::{
    borrow_deref_ref, clone_on_ref_ptr, cloned_ref_to_slice_refs, default_trait_access,
    explicit_auto_deref, explicit_deref_methods, implicit_clone, ownership_site::Site, suspicious_to_owned,
    unnecessary_to_owned,
};

use crate::source_policy::Active;

pub(crate) fn lower(
    node: &SyntaxNode,
    sites: &mut Vec<Site>,
    names: &whippy_resolved_rules::type_names::TypeNames,
) {
    let kind = node.kind();
    sites.extend(whippy_resolved_rules::zero_sized_map_values::lower(
        node, names,
    ));
    if kind == SyntaxKind::METHOD_CALL_EXPR {
        sites.extend(explicit_deref_methods::lower(node));
        sites.extend(clone_on_ref_ptr::lower(node));
        sites.extend(implicit_clone::lower(node));
        sites.extend(suspicious_to_owned::lower(node));
        sites.extend(unnecessary_to_owned::lower(node));
    } else if kind == SyntaxKind::CALL_EXPR {
        sites.extend(explicit_deref_methods::lower(node));
        sites.extend(default_trait_access::lower(node));
    } else if kind == SyntaxKind::REF_EXPR {
        sites.extend(borrow_deref_ref::lower(node));
        sites.extend(explicit_auto_deref::lower(node));
        sites.extend(cloned_ref_to_slice_refs::lower(node));
    } else if kind == SyntaxKind::PREFIX_EXPR {
        use whippy_syntax_rules::deref_addrof;
        if let Some(value) = deref_addrof::projected(node) {
            sites.push(Site::projected(node, &value, &deref_addrof::LINT));
        }
        sites.extend(explicit_auto_deref::lower(node));
    }
}

pub(crate) fn questions<'a>(item: &'a Active<'_>, every: bool) -> impl Iterator<Item = Ask> + 'a {
    item.source
        .facts
        .ownership
        .iter()
        .filter(move |site| every || item.enabled(site.range, site.lint))
        .map(Site::question)
}
