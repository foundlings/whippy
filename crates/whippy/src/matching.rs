//! Connect written matching sites to lint levels and semantic answers.
use crate::source_policy::Active;
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_levels::Lint;
use whippy_syntax_rules::{
    manual_let_else, match_as_ref, match_like_matches_macro, match_result_ok,
    redundant_pattern_matching, toplevel_ref_arg, unneeded_wildcard_pattern, unnested_or_patterns,
    wildcard_in_or_patterns,
};

#[derive(Default)]
pub struct Sites {
    borrow_matches: Vec<match_as_ref::BorrowMatch>,
    use_self_sites: Vec<whippy_resolved_rules::use_self::Site>,
    result_conditions: Vec<match_result_ok::ResultCondition>,
    variant_tests: Vec<redundant_pattern_matching::Test>,
    bindings: Vec<manual_let_else::Binding>,
    wildcard_arms: Vec<wildcard_in_or_patterns::WildcardArm>,
    boolean_branches: Vec<match_like_matches_macro::BooleanBranches>,
    shadowed: Vec<(Candidate, &'static Lint<'static>)>,
}

impl Sites {
    pub fn collect(
        &mut self,
        names: &whippy_resolved_rules::type_names::TypeNames,
        node: &SyntaxNode,
        candidates: &mut Vec<Candidate>,
    ) {
        if ast::PathType::can_cast(node.kind()) {
            self.use_self_sites
                .extend(whippy_resolved_rules::use_self::Site::lower_signature(
                    node, names,
                ));
            self.use_self_sites
                .extend(whippy_resolved_rules::use_self::Site::lower_recursive(node));
        }
        if matches!(
            node.kind(),
            ra_ap_syntax::SyntaxKind::PATH_EXPR | ra_ap_syntax::SyntaxKind::RECORD_EXPR
        ) {
            self.use_self_sites
                .extend(whippy_resolved_rules::use_self::Site::lower_expression(
                    node,
                ));
        }
        if ast::Pat::can_cast(node.kind()) {
            self.use_self_sites
                .extend(whippy_resolved_rules::use_self::Site::lower_pattern(node));
            candidates.extend(unnested_or_patterns::check(node));
            if let Some(site) = unneeded_wildcard_pattern::check(node, candidates) {
                self.shadowed.push((
                    site,
                    &unneeded_wildcard_pattern::REST_PATTERN_ACCESSIBLE_FIELD,
                ));
            }
        }
        if matches!(node.kind(), SyntaxKind::PARAM | SyntaxKind::LET_STMT)
            && let Some(site) = toplevel_ref_arg::check(node)
        {
            self.shadowed.push((site, &toplevel_ref_arg::REF_PATTERNS));
        }
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "the remaining syntax kinds have no matching candidate"
        )]
        match node.kind() {
            SyntaxKind::MATCH_EXPR | SyntaxKind::IF_EXPR => {
                self.boolean_branches
                    .extend(match_like_matches_macro::BooleanBranches::lower(node));
                if node.kind() == SyntaxKind::MATCH_EXPR {
                    self.borrow_matches
                        .extend(match_as_ref::BorrowMatch::lower(node));
                    self.variant_tests
                        .extend(redundant_pattern_matching::Test::lower(node));
                }
            },
            SyntaxKind::MACRO_CALL => {
                self.variant_tests
                    .extend(redundant_pattern_matching::Test::lower(node));
            },
            SyntaxKind::LET_EXPR => {
                self.result_conditions
                    .extend(match_result_ok::ResultCondition::lower(node));
                self.variant_tests
                    .extend(redundant_pattern_matching::Test::lower(node));
            },
            SyntaxKind::LET_STMT | SyntaxKind::EXPR_STMT => {
                self.bindings.extend(manual_let_else::Binding::lower(node));
            },
            SyntaxKind::MATCH_ARM => self
                .wildcard_arms
                .extend(wildcard_in_or_patterns::WildcardArm::lower(node)),
            _ => {},
        }
    }

    pub fn questions<'a>(
        &'a self,
        enabled: impl Fn(TextRange, &'static Lint<'static>) -> bool + Copy + 'a,
    ) -> impl Iterator<Item = Ask> + 'a {
        self.borrow_matches
            .iter()
            .filter(move |site| enabled(site.range, &match_as_ref::LINT))
            .flat_map(match_as_ref::BorrowMatch::questions)
            .chain(
                self.use_self_sites
                    .iter()
                    .filter(move |site| enabled(site.range, &whippy_resolved_rules::use_self::LINT))
                    .map(whippy_resolved_rules::use_self::Site::question),
            )
            .chain(
                self.result_conditions
                    .iter()
                    .filter(move |site| enabled(site.range, &match_result_ok::LINT))
                    .flat_map(match_result_ok::ResultCondition::questions),
            )
            .chain(
                self.variant_tests
                    .iter()
                    .filter(move |site| enabled(site.range, &redundant_pattern_matching::LINT))
                    .flat_map(redundant_pattern_matching::Test::questions),
            )
            .chain(
                self.bindings
                    .iter()
                    .filter(move |site| enabled(site.range, &manual_let_else::LINT))
                    .flat_map(manual_let_else::Binding::questions),
            )
            .chain(
                self.wildcard_arms
                    .iter()
                    .filter(move |site| enabled(site.range, &wildcard_in_or_patterns::LINT))
                    .map(wildcard_in_or_patterns::WildcardArm::question),
            )
    }

    pub fn written<'a>(&'a self, active: &'a Active<'_>) -> impl Iterator<Item = Candidate> + 'a {
        let binding_facts = Facts::default();
        let variant_facts = Facts::default();
        self.bindings
            .iter()
            .filter(move |site| site.questions().next().is_none() && binding_allowed(active, site))
            .filter_map(move |site| site.check(&binding_facts))
            .chain(
                self.variant_tests
                    .iter()
                    .filter(|site| site.questions().next().is_none())
                    .filter_map(move |site| site.check(&variant_facts)),
            )
            .chain(
                self.boolean_branches
                    .iter()
                    .filter(|site| {
                        !site
                            .some_patterns
                            .iter()
                            .any(|range| active.enabled(*range, &redundant_pattern_matching::LINT))
                    })
                    .map(|site| copy_candidate(&site.candidate)),
            )
            .chain(
                self.shadowed
                    .iter()
                    .filter(|(site, lint)| !active.enabled(site.range, lint))
                    .map(|(site, _)| copy_candidate(site)),
            )
    }

    pub fn resolved<'a>(
        &'a self,
        active: &'a Active<'_>,
        facts: &'a Facts,
    ) -> impl Iterator<Item = Candidate> + 'a {
        self.borrow_matches
            .iter()
            .filter_map(|site| site.check(facts))
            .chain(self.use_self_sites.iter().filter_map(move |site| {
                site.check(
                    facts,
                    active.package.settings.msrv.as_deref(),
                    active
                        .visit
                        .target
                        .package
                        .rust_version
                        .as_ref()
                        .map(|version| (version.major, version.minor)),
                    active.package.settings.recursive_self_in_type_definitions,
                )
            }))
            .chain(
                self.result_conditions
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                self.variant_tests
                    .iter()
                    .filter(|site| site.questions().next().is_some())
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                self.wildcard_arms
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                self.bindings
                    .iter()
                    .filter(|site| {
                        site.questions().next().is_some() && binding_allowed(active, site)
                    })
                    .filter_map(|site| site.check(facts)),
            )
    }
}

fn binding_allowed(active: &Active<'_>, site: &manual_let_else::Binding) -> bool {
    !site.suppressed_by_question_mark()
        || !active.enabled(site.range, &manual_let_else::QUESTION_MARK)
}

fn copy_candidate(site: &Candidate) -> Candidate {
    Candidate {
        lint: site.lint,
        range: site.range,
        message: site.message,
    }
}
