//! Connect the independent Option and Result branch checks to one source walk.
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_syntax_rules::{
    manual_filter, manual_map, manual_ok_err, manual_ok_or, manual_unwrap_or,
    manual_unwrap_or_default, question_mark, unnecessary_unwrap, unnecessary_unwrap_unchecked,
};

#[derive(Default)]
pub(crate) struct Sites {
    question_marks: Vec<question_mark::Site>,
    unwraps: Vec<unnecessary_unwrap::Site>,
    pub(crate) checked: Vec<unnecessary_unwrap::checked::Checked>,
    templates: Vec<unnecessary_unwrap::checked::Template>,
    borrowed_unwraps: Vec<unnecessary_unwrap::BorrowedSite>,
    direct_unwraps: Vec<unnecessary_unwrap::DirectSite>,
    compound_unwraps: Vec<unnecessary_unwrap::CompoundSite>,
    maps: Vec<manual_map::Site>,
    pub(crate) filters: Vec<manual_filter::Site>,
    unwrap_or: Vec<manual_unwrap_or::Site>,
    pub(crate) unwrap_or_default: Vec<manual_unwrap_or_default::Site>,
    ok_err: Vec<manual_ok_err::Site>,
    unchecked: Vec<unnecessary_unwrap_unchecked::Site>,
    ok_or: Vec<manual_ok_or::Site>,
}

impl Sites {
    pub(crate) fn observe(&mut self, node: &SyntaxNode) {
        if ast::MacroRules::can_cast(node.kind()) {
            self.templates
                .extend(unnecessary_unwrap::checked::Template::lower(node));
        } else if !self.templates.is_empty()
            && let Some(call) = ast::MacroCall::cast(node.clone())
        {
            self.checked
                .extend(self.templates.iter().filter_map(|t| t.invocation(&call)));
        }
        if ast::IfExpr::can_cast(node.kind()) {
            self.ok_err.extend(manual_ok_err::Site::lower(node));
            self.unwrap_or_default
                .extend(manual_unwrap_or_default::Site::lower(node));
            self.checked
                .extend(unnecessary_unwrap::checked::Checked::branch(node));
            self.unwrap_or.extend(manual_unwrap_or::Site::lower(node));
            self.filters.extend(manual_filter::Site::lower(node));
            self.maps.extend(manual_map::Site::lower(node));
            self.question_marks.extend(question_mark::Site::lower(node));
            self.unwraps.extend(unnecessary_unwrap::Site::lower(node));
            self.direct_unwraps
                .extend(unnecessary_unwrap::DirectSite::lower(node));
            self.borrowed_unwraps
                .extend(unnecessary_unwrap::BorrowedSite::lower(node));
        }
        if ast::LetStmt::can_cast(node.kind()) {
            self.question_marks.extend(question_mark::Site::lower(node));
        }
        if ast::MatchExpr::can_cast(node.kind()) {
            self.filters.extend(manual_filter::Site::lower(node));
            self.question_marks.extend(question_mark::Site::lower(node));
            self.maps.extend(manual_map::Site::lower(node));
            self.unwrap_or.extend(manual_unwrap_or::Site::lower(node));
            self.unwrap_or_default
                .extend(manual_unwrap_or_default::Site::lower(node));
            self.ok_err.extend(manual_ok_err::Site::lower(node));
        }
        if ast::MethodCallExpr::can_cast(node.kind()) {
            self.compound_unwraps
                .extend(unnecessary_unwrap::CompoundSite::lower(node));
            self.filters.extend(manual_filter::Site::lower(node));
            self.unchecked
                .extend(unnecessary_unwrap_unchecked::Site::lower(node));
            self.ok_or.extend(manual_ok_or::Site::lower(node));
        }
    }

    pub(crate) fn fallbacks<'a>(
        &'a self,
        active: &'a crate::source_policy::Active<'_>,
        facts: &'a Facts,
    ) -> impl Iterator<Item = (Candidate, &'a str)> {
        self.unwrap_or.iter().filter_map(move |site| {
            if !active.enabled(site.range, &manual_unwrap_or::LINT) {
                return None;
            }
            site.check(
                facts,
                active.enabled(site.range, &manual_unwrap_or_default::LINT),
            )
        })
    }

    pub(crate) fn mappings<'a>(
        &'a self,
        active: &'a crate::source_policy::Active<'_>,
        facts: &'a Facts,
    ) -> impl Iterator<Item = (Candidate, Option<&'a str>)> {
        self.maps.iter().filter_map(move |site| {
            if !active.enabled(site.range, &manual_map::LINT) {
                return None;
            }
            let policy =
                if active.enabled(site.range, &whippy_resolved_rules::option_map_unit_fn::LINT) {
                    manual_map::UnitPolicy::SuppressMap
                } else {
                    manual_map::UnitPolicy::AllowMap
                };
            site.check(facts, policy)
        })
    }

    pub(crate) fn question_edit(
        &self,
        range: ra_ap_syntax::TextRange,
    ) -> Option<question_mark::Edit<'_>> {
        self.question_marks
            .iter()
            .find(|site| site.range == range)?
            .edit()
    }

    pub(crate) fn borrowed_unwrap(
        &self,
        range: ra_ap_syntax::TextRange,
    ) -> Option<&unnecessary_unwrap::BorrowedSite> {
        self.borrowed_unwraps
            .iter()
            .find(|site| site.range == range)
    }

    pub(crate) fn direct_unwrap(
        &self,
        range: ra_ap_syntax::TextRange,
    ) -> Option<&unnecessary_unwrap::DirectSite> {
        self.direct_unwraps.iter().find(|site| site.range == range)
    }

    pub(crate) fn asks(
        &self,
        unit_policy: impl Fn(ra_ap_syntax::TextRange) -> manual_map::UnitPolicy,
        enabled: impl Fn(ra_ap_syntax::TextRange, &'static whippy_levels::Lint<'static>) -> bool,
    ) -> Vec<Ask> {
        let mut asks = Vec::new();
        for site in &self.checked {
            if enabled(site.range, &unnecessary_unwrap::LINT) {
                asks.push(site.question);
            }
        }
        for site in &self.question_marks {
            if enabled(site.range, &question_mark::LINT)
                && !enabled(site.range, &question_mark::QUESTION_MARK_USED)
            {
                asks.extend(site.questions());
            }
        }
        for site in &self.unwraps {
            if enabled(site.range, &unnecessary_unwrap::LINT) {
                asks.extend(site.questions());
            }
        }
        for site in &self.direct_unwraps {
            if enabled(site.range, &unnecessary_unwrap::LINT) {
                asks.push(site.question());
            }
        }
        for site in &self.compound_unwraps {
            if enabled(site.range, &unnecessary_unwrap::LINT) {
                asks.push(site.question());
            }
        }
        for site in &self.borrowed_unwraps {
            if enabled(site.range, &unnecessary_unwrap::LINT) {
                asks.push(site.question());
            }
        }
        for site in &self.maps {
            if enabled(site.range, &manual_map::LINT) {
                asks.extend(site.questions(unit_policy(site.range)));
            }
        }
        for site in &self.filters {
            if enabled(site.range, &manual_filter::LINT) {
                asks.extend(site.questions());
            }
        }
        for site in &self.unwrap_or {
            if enabled(site.range, &manual_unwrap_or::LINT) {
                asks.extend(site.questions());
            }
        }
        for site in &self.unwrap_or_default {
            if enabled(site.range, &manual_unwrap_or_default::LINT) {
                asks.extend(site.questions());
            }
        }
        for site in &self.ok_err {
            if enabled(site.range, &manual_ok_err::LINT) {
                asks.extend(site.questions());
            }
        }
        for site in &self.unchecked {
            if enabled(site.range, &unnecessary_unwrap_unchecked::LINT) {
                asks.extend(site.questions());
            }
        }
        for site in &self.ok_or {
            if enabled(site.range, &manual_ok_or::LINT) {
                asks.extend(site.questions());
            }
        }
        asks
    }

    pub(crate) fn candidates(
        &self,
        active: &crate::source_policy::Active<'_>,
        facts: Option<&Facts>,
    ) -> Vec<Candidate> {
        let mut candidates = Vec::new();
        let Some(facts) = facts else {
            return candidates;
        };
        for site in &self.question_marks {
            if active.enabled(site.range, &question_mark::LINT)
                && !active.enabled(site.range, &question_mark::QUESTION_MARK_USED)
            {
                candidates.extend(site.check(facts));
            }
        }
        for site in &self.direct_unwraps {
            if active.enabled(site.range, &unnecessary_unwrap::LINT) {
                candidates.extend(site.check(facts));
            }
        }
        for site in &self.unwraps {
            if active.enabled(site.range, &unnecessary_unwrap::LINT)
                && !self
                    .direct_unwrap(site.range)
                    .is_some_and(|direct| direct.check(facts).is_some())
            {
                candidates.extend(site.check(facts));
            }
        }
        for site in &self.borrowed_unwraps {
            if active.enabled(site.range, &unnecessary_unwrap::LINT) {
                candidates.extend(site.check(facts));
            }
        }
        for site in &self.compound_unwraps {
            if active.enabled(site.range, &unnecessary_unwrap::LINT) {
                candidates.extend(site.check(facts));
            }
        }
        for site in &self.unwrap_or_default {
            if site.edit.is_none() && active.enabled(site.range, &manual_unwrap_or_default::LINT) {
                candidates.extend(site.check(facts));
            }
        }
        for site in &self.ok_err {
            if active.enabled(site.range, &manual_ok_err::LINT) {
                candidates.extend(site.check(facts));
            }
        }
        for site in &self.unchecked {
            if active.enabled(site.range, &unnecessary_unwrap_unchecked::LINT) {
                candidates.extend(site.check(facts));
            }
        }
        for site in &self.ok_or {
            if active.enabled(site.range, &manual_ok_or::LINT) {
                candidates.extend(site.check(facts));
            }
        }
        candidates
    }
}
