//! Gather control-flow evidence during the existing syntax walk.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_syntax_rules::{
    branches_sharing_code, collapsible_match, if_same_then_else, ifs_same_cond, match_bool,
    needless_late_init, needless_match, never_loop, same_functions_in_if_condition,
    semicolon_if_nothing_returned, single_match, single_match_else,
};

#[derive(Default)]
pub(crate) struct Sites {
    pub(crate) guards:
        std::collections::HashMap<ra_ap_syntax::TextRange, Vec<collapsible_match::GuardEdit>>,
    pub(crate) reductions: Vec<never_loop::Reduction>,
    pub(crate) loop_headers: Vec<(ra_ap_syntax::TextRange, ra_ap_syntax::TextRange, String)>,
    loops: Vec<never_loop::Site>,
    nested: Vec<collapsible_match::Nested>,
    tails: Vec<semicolon_if_nothing_returned::Tail>,
    single_patterns: Vec<single_match::TwoArms>,
    pub(crate) rebuilt: Vec<needless_match::Rebuilt>,
    late: Vec<needless_late_init::Site>,
    equivalent: Vec<if_same_then_else::Site>,
    shared_ifs: Vec<branches_sharing_code::IfBranches>,
    shared_matches: Vec<branches_sharing_code::MatchTail>,
}

impl Sites {
    pub(crate) fn observe(&mut self, node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "other syntax does not begin a control-flow check"
        )]
        match node.kind() {
            SyntaxKind::LET_STMT => self.late.extend(needless_late_init::Site::lower(node)),
            SyntaxKind::BLOCK_EXPR => {
                self.tails
                    .extend(semicolon_if_nothing_returned::Tail::lower(node));
            },
            SyntaxKind::MATCH_EXPR | SyntaxKind::IF_EXPR => {
                self.nested.extend(collapsible_match::lower(node));
                self.rebuilt.extend(needless_match::Rebuilt::lower(node));
                if let Some(branch) = ast::IfExpr::cast(node.clone()) {
                    self.shared_ifs
                        .extend(branches_sharing_code::IfBranches::lower(&branch));
                    if let Some(hit) = if_same_then_else::check(&branch) {
                        candidates.push(hit);
                    } else {
                        self.equivalent
                            .extend(if_same_then_else::Site::lower(&branch));
                    }
                    ifs_same_cond::check(&branch, candidates);
                    same_functions_in_if_condition::check(&branch, candidates);
                } else {
                    if let Some(expression) = ast::MatchExpr::cast(node.clone()) {
                        if let Some((candidate, edits)) = collapsible_match::guard(&expression) {
                            self.guards.insert(candidate.range, edits);
                            candidates.push(candidate);
                        }
                        self.shared_matches
                            .extend(branches_sharing_code::MatchTail::lower(&expression));
                    }
                    self.single_patterns
                        .extend(single_match::TwoArms::lower(node));
                }
            },
            SyntaxKind::METHOD_CALL_EXPR => {
                self.reductions.extend(never_loop::Reduction::lower(node))
            },
            SyntaxKind::LOOP_EXPR | SyntaxKind::WHILE_EXPR | SyntaxKind::FOR_EXPR => {
                self.loop_headers.extend(never_loop::nested_header(node));
                if let Some(candidate) = never_loop::check(node) {
                    candidates.push(candidate);
                } else {
                    self.loops.extend(never_loop::Site::lower(node));
                }
            },
            _ => {},
        }
    }

    pub(crate) fn asks<'a>(
        &'a self,
        item: &'a crate::source_policy::Active<'_>,
        every: bool,
    ) -> impl Iterator<Item = Ask> + 'a {
        self.loops
            .iter()
            .filter(move |site| every || item.enabled(site.range, &never_loop::LINT))
            .flat_map(|site| site.questions.iter().copied())
            .chain(
                self.reductions
                    .iter()
                    .filter(move |site| every || item.enabled(site.range, &never_loop::LINT))
                    .flat_map(never_loop::Reduction::questions),
            )
            .chain(
                self.nested
                    .iter()
                    .filter(move |site| {
                        every || item.enabled(site.candidate.range, &collapsible_match::LINT)
                    })
                    .flat_map(|site| site.questions.iter().copied()),
            )
            .chain(
                self.tails
                    .iter()
                    .filter(move |site| {
                        every || item.enabled(site.range, &semicolon_if_nothing_returned::LINT)
                    })
                    .map(semicolon_if_nothing_returned::Tail::question),
            )
            .chain(
                self.late
                    .iter()
                    .filter(move |s| every || item.enabled(s.range, &needless_late_init::LINT))
                    .flat_map(needless_late_init::Site::asks),
            )
            .chain(
                self.equivalent
                    .iter()
                    .filter(move |s| every || item.enabled(s.range, &if_same_then_else::LINT))
                    .map(|s| s.ask),
            )
            .chain(
                self.shared_ifs
                    .iter()
                    .filter(move |site| {
                        (every || item.enabled(site.range, &branches_sharing_code::LINT))
                            && !(site.masks_identical
                                && item.enabled(site.range, &if_same_then_else::LINT))
                    })
                    .map(branches_sharing_code::IfBranches::question),
            )
            .chain(
                self.shared_matches
                    .iter()
                    .filter(move |site| {
                        every || item.enabled(site.range, &branches_sharing_code::LINT)
                    })
                    .map(branches_sharing_code::MatchTail::question),
            )
            .chain(
                self.rebuilt
                    .iter()
                    .filter(move |site| every || item.enabled(site.range, &needless_match::LINT))
                    .map(needless_match::Rebuilt::question),
            )
            .chain(
                self.single_patterns
                    .iter()
                    .filter(move |site| every || item.enabled(site.range, site.lint()))
                    .filter_map(single_match::TwoArms::question),
            )
    }

    pub(crate) fn candidates<'a>(
        &'a self,
        item: &'a crate::source_policy::Active<'_>,
        facts: Option<&'a Facts>,
    ) -> impl Iterator<Item = Candidate> + 'a {
        self.nested
            .iter()
            .filter_map(move |site| site.check(facts, item.package.settings.msrv.as_deref()))
            .chain(
                self.reductions
                    .iter()
                    .filter_map(move |site| site.resolve(facts?)),
            )
            .chain(
                self.loops
                    .iter()
                    .filter_map(move |site| site.resolve(facts?)),
            )
            .chain(self.late.iter().filter_map(move |s| s.resolve(facts)))
            .chain(self.tails.iter().filter_map(move |site| site.check(facts?)))
            .chain(
                self.equivalent
                    .iter()
                    .filter_map(move |s| s.resolve(facts?)),
            )
            .chain(self.shared_ifs.iter().filter_map(move |site| {
                if site.masks_identical && item.enabled(site.range, &if_same_then_else::LINT) {
                    return None;
                }
                site.check(facts?)
            }))
            .chain(
                self.shared_matches
                    .iter()
                    .filter_map(move |site| site.check(facts?)),
            )
            .chain(
                self.rebuilt
                    .iter()
                    .filter_map(move |site| site.check(facts?)),
            )
            .chain(self.single_patterns.iter().filter_map(move |site| {
                if site.boolean && item.enabled(site.range, &match_bool::LINT) {
                    return None;
                }
                let empty = Facts::default();
                let facts = facts.unwrap_or(&empty);
                single_match::check(site, facts).or_else(|| single_match_else::check(site, facts))
            }))
    }
}
