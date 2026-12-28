//! Collect directly written initialization and replacement idioms.
use ra_ap_syntax::{AstNode, SyntaxNode};
use whippy_resolved_rules::{
    memory_init::Site, uninit_vec, mem_replace_with_uninit, uninit_assumed_init,
    mem_replace_with_default, mem_replace_option_with_none, mem_replace_option_with_some,
    replace_box, manual_take,
};
pub(crate) fn lower(node: &SyntaxNode, sites: &mut Vec<Site>) {
    if ra_ap_syntax::ast::CallExpr::can_cast(node.kind()) {
        sites.extend(mem_replace_with_uninit::lower(node));
        sites.extend(mem_replace_with_default::lower(node));
        sites.extend(mem_replace_option_with_none::lower(node));
        sites.extend(mem_replace_option_with_some::lower(node));
    }
    if ra_ap_syntax::ast::MethodCallExpr::can_cast(node.kind()) {
        sites.extend(uninit_assumed_init::lower(node));
        sites.extend(uninit_vec::lower(node));
    }
    if ra_ap_syntax::ast::BinExpr::can_cast(node.kind()) {
        sites.extend(replace_box::lower(node));
    }
    if ra_ap_syntax::ast::IfExpr::can_cast(node.kind()) {
        sites.extend(manual_take::lower(node));
    }
}

impl crate::source_policy::Active<'_> {
    pub(crate) fn memory_questions(
        &self,
        every: bool,
    ) -> impl Iterator<Item = whippy_evidence::Ask> + '_ {
        self.source
            .facts
            .memory_sites
            .iter()
            .filter(move |site| every || self.enabled(site.range, site.lint))
            .flat_map(Site::asks)
    }
    pub(crate) fn memory_candidates<'a>(
        &'a self,
        facts: &'a whippy_evidence::Facts,
    ) -> impl Iterator<Item = whippy_candidate::Candidate> + 'a {
        self.source
            .facts
            .memory_sites
            .iter()
            .filter_map(move |site| site.check(facts))
    }
}
