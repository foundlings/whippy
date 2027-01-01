//! Lower written pointer sites during the file walk and apply scope precedence.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, PointerCheck, Want};
use whippy_resolved_rules::pointer_site::Site;
use whippy_resolved_rules::{
    cast_slice_different_sizes, cast_slice_from_raw_parts, cmp_null, crosspointer_transmute,
    eager_transmute, missing_transmute_annotations, ptr_as_ptr, ptr_cast_constness, ptr_eq,
    ptr_offset_by_literal, ptr_offset_with_cast, size_of_in_element_count, size_of_ref,
    swap_ptr_to_ref, transmute_bytes_to_str, transmute_int_to_bool, transmute_int_to_non_zero,
    transmute_null_to_fn, transmute_ptr_to_ptr, transmute_ptr_to_ref,
    transmutes_expressible_as_ptr_casts, transmuting_null, unsound_collection_transmute,
    useless_transmute, wrong_transmute, zst_offset,
};
use whippy_syntax_rules::{msrv, zero_ptr};

pub(crate) fn collect(
    node: &SyntaxNode,
    cast: Option<&whippy_resolved_rules::cast_lossless::Cast>,
    sites: &mut Vec<Site>,
    literal_edits: &mut Vec<ptr_offset_by_literal::LiteralOffsetEdit>,
    reference_cast_edits: &mut Vec<whippy_resolved_rules::ref_as_ptr::ReferenceCastEdit>,
    syntax: &mut Vec<Candidate>,
) {
    let kind = node.kind();
    if ast::AsmExpr::can_cast(kind) || ast::MacroCall::can_cast(kind) {
        sites.extend(whippy_resolved_rules::pointers_in_nomem_asm_block::lower(
            node,
        ));
    }
    if ast::BinExpr::can_cast(kind) {
        sites.extend(cmp_null::lower(node));
        sites.extend(ptr_eq::lower(node));
    } else if ast::CastExpr::can_cast(kind) {
        syntax.extend(zero_ptr::check(node));
        if let Some(site) = whippy_resolved_rules::ref_as_ptr::lower(node) {
            sites.push(site);
            if let Some(edit) = whippy_resolved_rules::ref_as_ptr::edit(node) {
                reference_cast_edits.push(edit);
            }
        }
        sites.extend(
            whippy_resolved_rules::borrow_as_ptr::explicit(node)
                .into_iter()
                .flatten(),
        );
        sites.extend(ptr_as_ptr::lower(node));
        sites.extend(whippy_resolved_rules::as_ptr_cast_mut::lower(node));
        sites.extend(ptr_cast_constness::lower(node));
        sites.extend(ptr_cast_constness::lower_null_method(node));
        if let Some(site) = cast_slice_from_raw_parts::explicit(node)
            && msrv::supports_at(node, (1, 42))
        {
            sites.push(site);
        }
        if cast.is_none_or(whippy_resolved_rules::cast_lossless::Cast::may_be_slice) {
            cast_slice_different_sizes::collect(node, sites);
        }
    } else if ast::RefExpr::can_cast(kind) {
        sites.extend(whippy_resolved_rules::borrow_as_ptr::implicit(node));
    } else if ast::MethodCallExpr::can_cast(kind) {
        if let Some((site, edit)) = ptr_offset_by_literal::lower(node)
            && msrv::supports_at(node, (1, 26))
        {
            sites.push(site);
            if let Some(edit) = edit {
                literal_edits.push(edit);
            }
        }
        if let Some(site) = ptr_offset_with_cast::lower(node)
            && msrv::supports_at(node, (1, 26))
        {
            sites.push(site);
        }
        sites.extend(zst_offset::lower(node));
        sites.extend(size_of_in_element_count::lower(node));
    } else if ast::CallExpr::can_cast(kind) {
        sites.extend(cast_slice_from_raw_parts::implicit(node));
        sites.extend(size_of_in_element_count::lower(node));
        sites.extend(size_of_ref::lower(node));
        sites.extend(crosspointer_transmute::lower(node));
        sites.extend(unsound_collection_transmute::lower(node));
        sites.extend(eager_transmute::lower(node));
        sites.extend(wrong_transmute::lower(node));
        sites.extend(useless_transmute::lower(node));
        sites.extend(missing_transmute_annotations::lower(node));
        sites.extend(transmute_int_to_non_zero::lower(node));
        sites.extend(transmute_int_to_bool::lower(node));
        sites.extend(transmuting_null::lower(node));
        sites.extend(transmute_null_to_fn::lower(node));
        sites.extend(transmute_ptr_to_ref::lower(node));
        sites.extend(transmute_ptr_to_ptr::lower(node));
        sites.extend(transmute_bytes_to_str::lower(node));
        sites.extend(transmutes_expressible_as_ptr_casts::lower(node));
        sites.extend(swap_ptr_to_ref::lower(node));
    }
}

pub(crate) fn findings<'a>(
    sites: &'a [Site],
    active: &'a crate::source_policy::Active<'_>,
    facts: &'a Facts,
) -> impl Iterator<Item = Candidate> + 'a {
    // Clippy gives all pointer inputs in one asm block a single primary diagnostic.
    let mut emitted = std::collections::BTreeSet::new();
    sites.iter().copied().filter_map(move |site| {
        let candidate = finding(site, active, facts)?;
        if let Some(group) = site.group()
            && !emitted.insert(group.start())
        {
            return None;
        }
        Some(candidate)
    })
}

fn finding(
    site: Site,
    active: &crate::source_policy::Active<'_>,
    facts: &Facts,
) -> Option<Candidate> {
    if !active.pointer(site) {
        return None;
    }
    if site.lint.name == ptr_eq::LINT.name
        && active.enabled(site.range, &cmp_null::LINT)
        && facts.holds(
            site.question().span,
            Want::PointerCheck(PointerCheck::NullComparison),
        )
    {
        return None;
    }
    site.finding(facts)
}
