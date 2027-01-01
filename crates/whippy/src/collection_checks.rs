//! Lower written collection expressions and connect each rule to its evidence.
use ra_ap_syntax::{ast, AstNode, SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_levels::Lint;
use whippy_resolved_rules::{
    assert_is_empty, comparison_to_empty, get_first, get_last_with_len, len_zero,
    stable_sort_primitive, unnecessary_first_then_check, unnecessary_get_then_check,
    unnecessary_min_or_max,
};

pub enum Site {
    Assertion(assert_is_empty::Site),
    EmptyComparison(comparison_to_empty::Site),
    First(get_first::Site),
    Sort(stable_sort_primitive::Site),
    Last(get_last_with_len::Site),
    Length(len_zero::Site),
    FirstThenCheck(unnecessary_first_then_check::Site),
    GetThenCheck(unnecessary_get_then_check::Site),
    SetContainsOrInsert(whippy_resolved_rules::set_contains_or_insert::Site),
    MinMax(unnecessary_min_or_max::Site),
    SortBy(whippy_resolved_rules::unnecessary_sort_by::Site),
    MapEntry(whippy_resolved_rules::map_entry::Site),
    FieldDefault(whippy_resolved_rules::field_reassign_with_default::Site),
    Retain(whippy_resolved_rules::manual_retain::Site),
    ForMap(whippy_resolved_rules::for_kv_map::Site),
    HashIteration(whippy_resolved_rules::iter_over_hash_type::Site),
    ClonedCollect(whippy_resolved_rules::iter_cloned_collect::Site),
    ManualClear(whippy_resolved_rules::manual_clear::Site),
    ManualMemcpy(whippy_resolved_rules::manual_memcpy::Site),
    ManualPopIf(whippy_resolved_rules::manual_pop_if::Site),
    SliceFill(whippy_resolved_rules::manual_slice_fill::Site),
    RedundantSlice(whippy_resolved_rules::redundant_slicing::Site),
    DerefSlice(whippy_resolved_rules::deref_by_slicing::Site),
    SingleRange(whippy_resolved_rules::single_range_in_vec_init::Site),
    ZeroRepeat(whippy_resolved_rules::zero_repeat_side_effects::Site),
    ManualRepeatN(whippy_resolved_rules::manual_repeat_n::Site),
    DefaultIterEmpty(whippy_resolved_rules::default_instead_of_iter_empty::Site),
    ChunksExact(whippy_resolved_rules::chunks_exact_to_as_chunks::Site),
    RangeZip(whippy_resolved_rules::range_zip_with_len::Site),
    ManualSliceSize(whippy_resolved_rules::manual_slice_size_calculation::Site),
    SameItemPush(whippy_resolved_rules::same_item_push::Site),
    NeedlessCollect(whippy_resolved_rules::needless_collect::Site),
    ClonedInsteadOfCopied(whippy_resolved_rules::cloned_instead_of_copied::Site),
}

impl Site {
    pub fn collect(node: &SyntaxNode, sites: &mut Vec<Self>) {
        if ast::MethodCallExpr::can_cast(node.kind()) {
            let Some(call) = ast::MethodCallExpr::cast(node.clone()) else {
                return;
            };
            let Some(name) = call.name_ref() else {
                return;
            };
            match name.text() {
                "sort" => sites.extend(stable_sort_primitive::Site::lower(&call).map(Self::Sort)),
                "cloned" => sites.extend(
                    whippy_resolved_rules::cloned_instead_of_copied::Site::lower(&call)
                        .map(Self::ClonedInsteadOfCopied),
                ),
                "chunks_exact" | "chunks_exact_mut" => sites.extend(
                    whippy_resolved_rules::chunks_exact_to_as_chunks::Site::lower(node)
                        .map(Self::ChunksExact),
                ),
                "zip" => sites.extend(
                    whippy_resolved_rules::range_zip_with_len::Site::lower(node)
                        .map(Self::RangeZip),
                ),
                "take" => sites.extend(
                    whippy_resolved_rules::manual_repeat_n::Site::lower(node)
                        .map(Self::ManualRepeatN),
                ),
                "sort_by" | "sort_unstable_by" => sites.extend(
                    whippy_resolved_rules::unnecessary_sort_by::Site::lower(&call)
                        .map(Self::SortBy),
                ),
                "truncate" => sites.extend(
                    whippy_resolved_rules::manual_clear::Site::lower(&call).map(Self::ManualClear),
                ),
                "collect" => {
                    sites.extend(
                        whippy_resolved_rules::iter_cloned_collect::Site::lower(&call)
                            .map(Self::ClonedCollect),
                    );
                    sites.extend(
                        whippy_resolved_rules::needless_collect::Site::lower(&call)
                            .map(Self::NeedlessCollect),
                    );
                    sites.extend(
                        whippy_resolved_rules::needless_collect::Site::lower_indirect(&call)
                            .map(Self::NeedlessCollect),
                    );
                },
                "get" => {
                    sites.extend(get_first::Site::lower(&call, node).map(Self::First));
                    sites.extend(get_last_with_len::Site::lower(&call, node).map(Self::Last));
                },
                "is_none" | "is_some" => {
                    sites.extend(
                        unnecessary_first_then_check::Site::lower(&call).map(Self::FirstThenCheck),
                    );
                    sites.extend(
                        unnecessary_get_then_check::Site::lower(&call).map(Self::GetThenCheck),
                    );
                },
                "min" | "max" => {
                    sites.extend(unnecessary_min_or_max::Site::lower(&call, node).map(Self::MinMax))
                },
                "eq" | "ne" => {
                    sites.extend(comparison_to_empty::Site::lower(node).map(Self::EmptyComparison))
                },
                _ => {},
            }
        } else if ast::CallExpr::can_cast(node.kind()) {
            sites.extend(
                whippy_resolved_rules::default_instead_of_iter_empty::Site::lower(node)
                    .map(Self::DefaultIterEmpty),
            );
        } else if ast::IfExpr::can_cast(node.kind()) {
            let branch = ast::IfExpr::cast(node.clone());
            if let Some(branch) = branch {
                sites.extend(
                    whippy_resolved_rules::set_contains_or_insert::Site::lower(&branch)
                        .map(Self::SetContainsOrInsert),
                );
                sites.extend(
                    whippy_resolved_rules::manual_pop_if::Site::lower(node).map(Self::ManualPopIf),
                );
                sites.extend(
                    whippy_resolved_rules::map_entry::Site::lower(&branch).map(Self::MapEntry),
                );
            }
        } else if ast::ForExpr::can_cast(node.kind()) {
            if let Some(loop_) = ast::ForExpr::cast(node.clone()) {
                sites.extend(
                    whippy_resolved_rules::manual_memcpy::Site::lower(&loop_)
                        .map(Self::ManualMemcpy),
                );
                sites.extend(
                    whippy_resolved_rules::same_item_push::Site::lower(node)
                        .map(Self::SameItemPush),
                );
                sites.extend(
                    whippy_resolved_rules::for_kv_map::Site::lower(&loop_).map(Self::ForMap),
                );
                sites.extend(
                    whippy_resolved_rules::iter_over_hash_type::Site::lower(&loop_)
                        .map(Self::HashIteration),
                );
                sites.extend(
                    whippy_resolved_rules::manual_slice_fill::Site::lower(&loop_)
                        .map(Self::SliceFill),
                );
            }
        } else if ast::StmtList::can_cast(node.kind()) {
            if let Some(list) = ast::StmtList::cast(node.clone()) {
                sites.extend(
                    whippy_resolved_rules::field_reassign_with_default::Site::lower(&list)
                        .map(Self::FieldDefault),
                );
            }
        } else if ast::RefExpr::can_cast(node.kind()) {
            sites.extend(
                whippy_resolved_rules::deref_by_slicing::Site::lower(node).map(Self::DerefSlice),
            );
            sites.extend(
                whippy_resolved_rules::redundant_slicing::Site::lower(node)
                    .map(Self::RedundantSlice),
            );
        } else if ast::ArrayExpr::can_cast(node.kind()) {
            sites.extend(
                whippy_resolved_rules::single_range_in_vec_init::Site::lower(node)
                    .map(Self::SingleRange),
            );
            sites.extend(
                whippy_resolved_rules::zero_repeat_side_effects::Site::lower(node)
                    .map(Self::ZeroRepeat),
            );
        } else if ast::MacroCall::can_cast(node.kind()) {
            sites.extend(assert_is_empty::Site::lower(node).map(Self::Assertion));
            sites.extend(
                whippy_resolved_rules::single_range_in_vec_init::Site::lower(node)
                    .map(Self::SingleRange),
            );
            sites.extend(
                whippy_resolved_rules::zero_repeat_side_effects::Site::lower(node)
                    .map(Self::ZeroRepeat),
            );
        } else if ast::BinExpr::can_cast(node.kind()) {
            if let Some(assignment) = ast::BinExpr::cast(node.clone()) {
                sites.extend(
                    whippy_resolved_rules::manual_retain::Site::lower(&assignment)
                        .map(Self::Retain),
                );
            }
            sites.extend(len_zero::Site::lower(node).map(Self::Length));
            sites.extend(comparison_to_empty::Site::lower(node).map(Self::EmptyComparison));
            sites.extend(
                whippy_resolved_rules::manual_slice_size_calculation::Site::with_bindings(node)
                    .map(Self::ManualSliceSize),
            );
        } else if ast::LetExpr::can_cast(node.kind()) {
            sites.extend(comparison_to_empty::Site::lower(node).map(Self::EmptyComparison));
        }
    }

    pub fn target(&self) -> (TextRange, &'static Lint<'static>) {
        match self {
            Self::Assertion(site) => (site.range, &assert_is_empty::LINT),
            Self::EmptyComparison(site) => (site.range, &comparison_to_empty::LINT),
            Self::First(site) => (site.range, &get_first::LINT),
            Self::Sort(site) => (site.range, &stable_sort_primitive::LINT),
            Self::Last(site) => (site.range, &get_last_with_len::LINT),
            Self::Length(site) => (site.range, &len_zero::LINT),
            Self::FirstThenCheck(site) => (site.range, &unnecessary_first_then_check::LINT),
            Self::GetThenCheck(site) => (site.range, &unnecessary_get_then_check::LINT),
            Self::SetContainsOrInsert(site) => (
                {
                    let [first, _] = site.ranges;
                    first
                },
                &whippy_resolved_rules::set_contains_or_insert::LINT,
            ),
            Self::MinMax(site) => (site.range, &unnecessary_min_or_max::LINT),
            Self::SortBy(site) => (
                site.range,
                &whippy_resolved_rules::unnecessary_sort_by::LINT,
            ),
            Self::MapEntry(site) => (site.range, &whippy_resolved_rules::map_entry::LINT),
            Self::FieldDefault(site) => (
                site.range,
                &whippy_resolved_rules::field_reassign_with_default::LINT,
            ),
            Self::Retain(site) => (site.range, &whippy_resolved_rules::manual_retain::LINT),
            Self::ForMap(site) => (site.range, &whippy_resolved_rules::for_kv_map::LINT),
            Self::HashIteration(site) => (
                site.range,
                &whippy_resolved_rules::iter_over_hash_type::LINT,
            ),
            Self::ClonedCollect(site) => (
                site.range,
                &whippy_resolved_rules::iter_cloned_collect::LINT,
            ),
            Self::ManualClear(site) => (site.range, &whippy_resolved_rules::manual_clear::LINT),
            Self::ManualPopIf(site) => (site.range, &whippy_resolved_rules::manual_pop_if::LINT),
            Self::SliceFill(site) => (site.range, &whippy_resolved_rules::manual_slice_fill::LINT),
            Self::RedundantSlice(site) => {
                (site.range, &whippy_resolved_rules::redundant_slicing::LINT)
            },
            Self::DerefSlice(site) => (site.range, &whippy_resolved_rules::deref_by_slicing::LINT),
            Self::SingleRange(site) => (
                site.range,
                &whippy_resolved_rules::single_range_in_vec_init::LINT,
            ),
            Self::ZeroRepeat(site) => (
                site.range,
                &whippy_resolved_rules::zero_repeat_side_effects::LINT,
            ),
            Self::ManualRepeatN(site) => {
                (site.range, &whippy_resolved_rules::manual_repeat_n::LINT)
            },
            Self::DefaultIterEmpty(site) => (
                site.range,
                &whippy_resolved_rules::default_instead_of_iter_empty::LINT,
            ),
            Self::ChunksExact(site) => (
                site.range,
                &whippy_resolved_rules::chunks_exact_to_as_chunks::LINT,
            ),
            Self::RangeZip(site) => (site.range, &whippy_resolved_rules::range_zip_with_len::LINT),
            Self::ManualMemcpy(site) => (site.range, &whippy_resolved_rules::manual_memcpy::LINT),
            Self::ManualSliceSize(site) => (
                site.range,
                &whippy_resolved_rules::manual_slice_size_calculation::LINT,
            ),
            Self::SameItemPush(site) => (site.range, &whippy_resolved_rules::same_item_push::LINT),
            Self::NeedlessCollect(site) => {
                (site.range, &whippy_resolved_rules::needless_collect::LINT)
            },
            Self::ClonedInsteadOfCopied(site) => (
                site.range,
                &whippy_resolved_rules::cloned_instead_of_copied::LINT,
            ),
        }
    }

    pub fn ask(&self, asks: &mut Vec<Ask>, configured: Option<&str>, manifest: Option<(u64, u64)>) {
        match self {
            Self::Assertion(site) => asks.push(site.ask()),
            Self::EmptyComparison(site) => asks.extend(site.asks()),
            Self::First(site) => asks.push(site.ask()),
            Self::Sort(site) => asks.push(site.ask()),
            Self::Last(site) => asks.extend(site.asks()),
            Self::Length(site) => asks.extend(site.asks(configured, manifest)),
            Self::FirstThenCheck(site) => asks.extend(site.asks()),
            Self::GetThenCheck(site) => asks.extend(site.asks()),
            Self::SetContainsOrInsert(site) => asks.extend(site.asks()),
            Self::MinMax(site) => asks.extend(site.asks()),
            Self::SortBy(site) => asks.push(site.ask()),
            Self::MapEntry(site) => site.asks(asks),
            Self::FieldDefault(site) => asks.push(site.ask()),
            Self::Retain(site) => asks.push(site.ask()),
            Self::ForMap(site) => asks.push(site.ask()),
            Self::HashIteration(site) => asks.push(site.ask()),
            Self::ClonedCollect(site) => site.asks(asks),
            Self::ManualClear(site) => asks.push(site.ask()),
            Self::ManualPopIf(site) => asks.push(site.ask()),
            Self::SliceFill(site) => asks.push(site.ask()),
            Self::RedundantSlice(site) => site.asks(asks),
            Self::DerefSlice(site) => site.asks(asks),
            Self::SingleRange(site) => site.ask(asks),
            Self::ZeroRepeat(site) => asks.extend(site.ask()),
            Self::ManualRepeatN(site) => site.asks(asks),
            Self::DefaultIterEmpty(site) => asks.push(site.ask()),
            Self::ChunksExact(site) => {
                asks.push(site.ask());
                asks.push(site.const_evaluatable_ask());
                asks.push(site.definition_ask());
            },
            Self::RangeZip(site) => site.asks(asks),
            Self::ManualMemcpy(site) => asks.push(site.ask()),
            Self::ManualSliceSize(site) => asks.push(site.ask()),
            Self::SameItemPush(site) => site.asks(asks),
            Self::NeedlessCollect(site) => asks.push(site.ask()),
            Self::ClonedInsteadOfCopied(site) => asks.push(site.ask()),
        }
    }

    pub fn check_with_msrv(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        match self {
            Self::ManualPopIf(site) => site.check_with_msrv(facts, configured),
            Self::Assertion(site) => site.check(facts),
            Self::EmptyComparison(site) => site.check(facts),
            Self::First(site) => site.check(facts),
            Self::Sort(site) => site.check(facts),
            Self::Last(site) => site.check(facts),
            Self::Length(site) => site.check(facts, configured, manifest),
            Self::FirstThenCheck(site) => site.check(facts),
            Self::GetThenCheck(site) => site.check(facts),
            Self::SetContainsOrInsert(site) => site.check(facts),
            Self::MinMax(site) => site.check(facts),
            Self::SortBy(site) => site.check(facts),
            Self::MapEntry(site) => site.check(facts),
            Self::FieldDefault(site) => site.check(facts),
            Self::Retain(site) => site.check(facts),
            Self::ForMap(site) => site.check(facts),
            Self::HashIteration(site) => site.check(facts),
            Self::ClonedCollect(site) => site.check(facts),
            Self::ManualClear(site) => site.check(facts),
            Self::SliceFill(site) => site.check(facts),
            Self::RedundantSlice(site) => site.check(facts),
            Self::DerefSlice(site) => site.check(facts),
            Self::SingleRange(site) => site.check(facts),
            Self::ZeroRepeat(site) => site.candidate(facts),
            Self::ManualRepeatN(site) => site.check(facts),
            Self::DefaultIterEmpty(site) => site.check(facts),
            Self::ChunksExact(site) => site.check(facts),
            Self::RangeZip(site) => site.check(facts),
            Self::ManualMemcpy(site) => site.check(facts),
            Self::ManualSliceSize(site) => site.check(facts),
            Self::SameItemPush(site) => site.check(facts),
            Self::NeedlessCollect(site) => site.check(facts),
            Self::ClonedInsteadOfCopied(site) => site
                .check(facts, configured, manifest)
                .map(|(candidate, _)| candidate),
        }
    }
}

#[cfg(test)]
#[path = "printed_empty_tests.rs"]
mod printed_empty_tests;
