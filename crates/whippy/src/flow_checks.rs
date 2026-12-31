//! Collect independent flow checks and the small semantic questions they need.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_resolved_rules::infinite_loop;
use whippy_evidence::{Ask, Facts};
use whippy_syntax_rules::{
    for_loops_over_fallibles, irrefutable_let_patterns, manual_while_let_some, missing_spin_loop,
    unused_comparisons,
};

#[derive(Default)]
pub(crate) struct Sites {
    future_calls: crate::future_calls::Sites,
    irrefutable: Vec<irrefutable_let_patterns::Site>,
    comparisons: Vec<unused_comparisons::Comparison>,
    checked_conversions: Vec<whippy_resolved_rules::checked_conversions::Site>,
    fallible_loops: Vec<for_loops_over_fallibles::Site>,
    spin_loops: Vec<missing_spin_loop::Site>,
    pop_loops: Vec<manual_while_let_some::Site>,
    infinite_loops: Vec<infinite_loop::Site>,
}

impl Sites {
    pub(crate) fn observe(&mut self, node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
        self.future_calls.observe(node);
        if let Some(branch) = ast::IfExpr::cast(node.clone())
            && let Some(candidate) = whippy_syntax_rules::manual_assert::check(&branch)
        {
            candidates.push(candidate);
        }
        self.infinite_loops.extend(infinite_loop::Site::lower(node));
        if ast::StmtList::can_cast(node.kind()) {
            candidates.extend(whippy_syntax_rules::unreachable_code::check(node));
        }
        if ast::LetExpr::can_cast(node.kind()) {
            self.irrefutable
                .extend(irrefutable_let_patterns::Site::lower(node));
        }
        if ast::BinExpr::can_cast(node.kind()) {
            self.comparisons
                .extend(unused_comparisons::Comparison::lower(node));
            self.checked_conversions.extend(
                whippy_resolved_rules::checked_conversions::Site::lower(node)
                    .filter(|_| whippy_syntax_rules::msrv::supports_at(node, (1, 34))),
            );
        }
        if ast::ForExpr::can_cast(node.kind()) {
            self.fallible_loops
                .extend(for_loops_over_fallibles::Site::lower(node));
        }
        if ast::WhileExpr::can_cast(node.kind()) {
            self.spin_loops.extend(missing_spin_loop::Site::lower(node));
            self.pop_loops
                .extend(manual_while_let_some::Site::lower(node));
        }
    }

    pub(crate) fn asks<'a>(
        &'a self,
        item: &'a crate::source_policy::Active<'_>,
        every: bool,
    ) -> impl Iterator<Item = Ask> + 'a {
        self.irrefutable
            .iter()
            .filter(move |site| every || item.enabled(site.range, &irrefutable_let_patterns::LINT))
            .map(irrefutable_let_patterns::Site::question)
            .chain(
                self.infinite_loops
                    .iter()
                    .filter(move |site| every || item.enabled(site.range, &infinite_loop::LINT))
                    .map(infinite_loop::Site::question),
            )
            .chain(
                self.comparisons
                    .iter()
                    .filter(move |site| {
                        every || item.enabled(site.range, &unused_comparisons::LINT)
                    })
                    .map(unused_comparisons::Comparison::question),
            )
            .chain(
                self.checked_conversions
                    .iter()
                    .filter(move |site| {
                        every
                            || item.enabled(
                                site.range,
                                &whippy_resolved_rules::checked_conversions::LINT,
                            )
                    })
                    .flat_map(whippy_resolved_rules::checked_conversions::Site::asks),
            )
            .chain(
                self.future_calls
                    .asks(|range, lint| item.enabled(range, lint), every),
            )
            .chain(
                self.fallible_loops
                    .iter()
                    .filter(move |site| {
                        every || item.enabled(site.range, &for_loops_over_fallibles::LINT)
                    })
                    .map(for_loops_over_fallibles::Site::question),
            )
            .chain(
                self.spin_loops
                    .iter()
                    .filter(move |site| every || item.enabled(site.range, &missing_spin_loop::LINT))
                    .map(missing_spin_loop::Site::question),
            )
            .chain(
                self.pop_loops
                    .iter()
                    .filter(move |site| {
                        every || item.enabled(site.range, &manual_while_let_some::LINT)
                    })
                    .map(manual_while_let_some::Site::question),
            )
    }

    pub(crate) fn candidates(
        &self,
        item: &crate::source_policy::Active<'_>,
        facts: Option<&Facts>,
    ) -> Vec<Candidate> {
        let Some(facts) = facts else {
            return Vec::new();
        };
        self.irrefutable
            .iter()
            .filter_map(|site| site.check(facts))
            .chain(self.comparisons.iter().filter_map(|site| site.check(facts)))
            .chain(
                self.checked_conversions
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                self.fallible_loops
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(self.spin_loops.iter().filter_map(|site| site.check(facts)))
            .chain(self.pop_loops.iter().filter_map(|site| site.check(facts)))
            .chain(
                self.infinite_loops
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(self.future_calls.candidates(facts))
            .filter(|candidate| item.enabled(candidate.range, candidate.lint))
            .collect()
    }
}
