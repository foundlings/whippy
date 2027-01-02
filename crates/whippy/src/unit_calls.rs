//! Written call and binding shapes for the unit type checks.
use crate::unit_constructors::{Exports, Scope, Value};
use ra_ap_syntax::SyntaxNode;
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_resolved_rules::{
    ignored_unit_patterns, let_unit_value, map_collect_result_unit, option_map_unit_fn,
    result_map_unit_fn, unit_arg, unit_cmp, unit_hash, unit_return_expecting_ord,
};

#[derive(Default)]
pub(crate) struct Sites {
    comparisons: Vec<unit_cmp::Site>,
    hashes: Vec<unit_hash::Site>,
    ord_returns: Vec<unit_return_expecting_ord::Site>,
    arguments: Vec<unit_arg::Site>,
    pub(crate) ignored_patterns: Vec<ignored_unit_patterns::Site>,
    bindings: Vec<(let_unit_value::Site, Value)>,
    pub(crate) exports: Exports,
    pub(crate) option_maps: Vec<option_map_unit_fn::Site>,
    result_maps: Vec<result_map_unit_fn::Site>,
    map_collects: Vec<map_collect_result_unit::Site>,
}

impl Sites {
    pub(crate) fn observe(
        &mut self,
        node: &SyntaxNode,
        values: &mut unit_arg::LiteralResults,
        scope: &mut Scope,
    ) {
        self.exports.observe(node);
        self.comparisons.extend(unit_cmp::Site::lower(node));
        self.hashes.extend(unit_hash::Site::lower(node));
        self.ord_returns
            .extend(unit_return_expecting_ord::Site::lower(node));
        self.arguments.extend(unit_arg::Site::lower(node, values));
        self.ignored_patterns
            .extend(ignored_unit_patterns::Site::lower(node));
        if let Some(site) = let_unit_value::Site::lower(node) {
            self.bindings.push((site, scope.value(node)));
        }
        self.option_maps
            .extend(option_map_unit_fn::Site::lower(node));
        self.result_maps
            .extend(result_map_unit_fn::Site::lower(node));
        self.map_collects
            .extend(map_collect_result_unit::Site::lower(node));
    }

    pub(crate) fn asks(&self, active: &crate::source_policy::Active<'_>, every: bool) -> Vec<Ask> {
        let mut asks = Vec::new();
        for site in &self.ignored_patterns {
            if every || active.enabled(site.range, &ignored_unit_patterns::LINT) {
                asks.push(site.ask());
            }
        }
        for site in &self.comparisons {
            if every || active.enabled(site.range, &unit_cmp::LINT) {
                asks.extend(site.asks());
            }
        }
        for site in &self.hashes {
            if every || active.enabled(site.range, &unit_hash::LINT) {
                asks.push(site.ask());
            }
        }
        for site in &self.ord_returns {
            if every || active.enabled(site.range, &unit_return_expecting_ord::LINT) {
                asks.extend(site.asks());
            }
        }
        for site in &self.arguments {
            if every || active.enabled(site.range, &unit_arg::LINT) {
                asks.push(site.ask());
            }
        }
        for (site, value) in &self.bindings {
            if (every || active.enabled(site.range, &let_unit_value::LINT))
                && !active.child_units.known(value)
            {
                asks.push(site.ask());
            }
        }
        for site in &self.option_maps {
            if every || active.enabled(site.range, &option_map_unit_fn::LINT) {
                asks.extend(site.asks());
            }
        }
        for site in &self.result_maps {
            if every || active.enabled(site.range, &result_map_unit_fn::LINT) {
                asks.extend(site.asks());
            }
        }
        for site in &self.map_collects {
            if every || active.enabled(site.range, &map_collect_result_unit::LINT) {
                asks.push(site.ask());
            }
        }
        asks
    }

    pub(crate) fn bindings(&self) -> impl Iterator<Item = &let_unit_value::Site> {
        self.bindings.iter().map(|(site, _)| site)
    }

    pub(crate) fn candidates(&self, facts: &Facts) -> Vec<Candidate> {
        let mut candidates = Vec::new();
        candidates.extend(self.comparisons.iter().filter_map(|site| site.check(facts)));
        candidates.extend(self.hashes.iter().filter_map(|site| site.check(facts)));
        candidates.extend(self.ord_returns.iter().filter_map(|site| site.check(facts)));
        candidates.extend(self.arguments.iter().filter_map(|site| site.check(facts)));

        candidates.extend(self.option_maps.iter().filter_map(|site| site.check(facts)));
        candidates.extend(self.result_maps.iter().filter_map(|site| site.check(facts)));
        candidates.extend(
            self.map_collects
                .iter()
                .filter_map(|site| site.check(facts)),
        );
        candidates
    }
}
