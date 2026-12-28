//! Lower vector rules from the existing source walk.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_resolved_rules::{
    drain_collect, extend_with_drain, rc_clone_in_vec_init, repeat_vec_with_capacity,
    reserve_after_initialization, slow_vector_initialization, useless_vec, vec_init_then_push,
    vec_resize_to_zero, vector,
};

pub(crate) fn lower(node: &SyntaxNode, sites: &mut Vec<vector::Site>) {
    if ast::StmtList::can_cast(node.kind()) {
        for init in vector::initializations(node) {
            sites.extend(vec_init_then_push::lower(&init));
            sites.extend(reserve_after_initialization::lower(&init));
            sites.extend(slow_vector_initialization::lower(&init));
        }
    } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
        sites.extend(vec_resize_to_zero::lower(&call));
        sites.extend(extend_with_drain::lower(&call));
        sites.extend(drain_collect::lower(&call));
    } else if let Some(call) = ast::CallExpr::cast(node.clone()) {
        sites.extend(
            repeat_vec_with_capacity::call_site(&call).filter(|site| supported(node, site)),
        );
    } else if ast::MacroCall::can_cast(node.kind()) {
        sites.extend(repeat_vec_with_capacity::macro_site(node));
        sites.extend(rc_clone_in_vec_init::lower(node));
        sites.extend(useless_vec::lower(node).filter(|site| supported(node, site)));
    }
}

fn supported(node: &SyntaxNode, site: &vector::Site) -> bool {
    site.minimum
        .is_none_or(|version| whippy_syntax_rules::msrv::supports_at(node, version))
}

impl crate::source_policy::Active<'_> {
    pub(crate) fn vector_questions(
        &self,
        every: bool,
    ) -> impl Iterator<Item = whippy_evidence::Ask> + '_ {
        self.source
            .facts
            .vector_sites
            .iter()
            .filter(move |site| every || self.enabled(site.range, site.lint))
            .flat_map(vector::Site::asks)
    }

    pub(crate) fn vector_candidates<'a>(
        &'a self,
        facts: &'a whippy_evidence::Facts,
    ) -> impl Iterator<Item = whippy_candidate::Candidate> + 'a {
        self.source
            .facts
            .vector_sites
            .iter()
            .filter_map(move |site| site.check(facts))
    }
}

