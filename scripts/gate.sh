#!/bin/sh
set -eu
export CARGO_NET_OFFLINE=true

usage() {
    echo 'Usage: sh scripts/gate.sh [--test [PACKAGE] | --clippy [PACKAGE] | --full | --help]'
    echo 'The default checks formatting and saved inventories without building or running tests.'
}

invalid() {
    usage >&2
    exit 2
}

rust_checks() {
    case "$1" in
        --test)
            shift
            nice -n 15 cargo test --locked --release "$@" --tests -- --test-threads=4
            ;;
        --clippy)
            shift
            nice -n 15 cargo clippy --locked "$@" --all-targets -- -D warnings
            ;;
    esac
}

if [ "$#" -gt 0 ]; then
    case "$1" in
        --test|--clippy)
            case "$#" in
                1) rust_checks "$1" --workspace ;;
                2)
                    case "$2" in ''|-*|*[!A-Za-z0-9_-]*) invalid ;; esac
                    rust_checks "$1" -p "$2"
                    ;;
                *) invalid ;;
            esac
            exit 0
            ;;
        --help) [ "$#" = 1 ] || invalid; usage; exit 0 ;;
        --full) [ "$#" = 1 ] || invalid ;;
        *) invalid ;;
    esac
fi

nice -n 15 cargo fmt --all --check
nice -n 15 python3 scripts/clippy_suite.py --check
nice -n 15 python3 scripts/check-nagz-default-inventory.py
nice -n 15 python3 scripts/clippy_index.py --check
nice -n 15 python3 scripts/scan_ui.py --check
if [ "$#" = 0 ]; then
    exit 0
fi

mkdir -p scratch
rust_checks --clippy --workspace
nice -n 15 cargo build --locked --release -p whippy -p whippy-worker -p option-unwrap
rust_checks --test --workspace
nice -n 15 python3 scripts/check-lint-abi.py
nice -n 15 python3 scripts/check-native-contract.py
nice -n 15 cargo build --locked --offline -p whippy-fixture-other -p whippy-fixture-syntax -p whippy-fixture-semantic -p whippy-fixture-auxiliary -p whippy-fixture-units -p whippy-fixture-join
nice -n 15 python3 scripts/check-native-lints.py
nice -n 15 python3 scripts/check-native-syntax.py
nice -n 15 python3 scripts/check-native-policy.py
nice -n 15 python3 scripts/check-native-semantic.py
nice -n 15 python3 scripts/check-native-branches.py
nice -n 15 python3 scripts/check-native-auxiliary.py
nice -n 15 python3 scripts/check-native-units.py
nice -n 15 python3 scripts/check-native-join.py
nice -n 15 python3 scripts/check-native-targets.py
case "$(uname -s)" in
    Darwin|Linux) nice -n 15 python3 scripts/check-inventory.py ;;
esac
nice -n 15 python3 scripts/check-discard-match.py
nice -n 15 python3 scripts/check-result-owned.py
status_file=$(mktemp scratch/gate-status.XXXXXXXX)
trap 'rm -f "$status_file"' EXIT
target/release/whippy --lint-status >"$status_file"
cmp "$status_file" docs/lint-status.md
nice -n 15 python3 scripts/clippy_catalog.py --check
nice -n 15 python3 scripts/rustc_catalog.py --check
nice -n 15 python3 -m unittest discover -s scripts
if [ -n "${WHIPPY_NAGZ:-}" ]; then
    nice -n 15 python3 scripts/compare-nagz.py "$WHIPPY_NAGZ" --check
    nice -n 15 python3 scripts/check-nagz-wrapped-bool.py "$WHIPPY_NAGZ"
fi
nice -n 15 python3 scripts/compare-live.py
nice -n 15 python3 scripts/check-parameters.py
nice -n 15 python3 scripts/check-unused-local.py
nice -n 15 python3 scripts/check-call-local.py
nice -n 15 python3 scripts/check-statements.py
nice -n 15 python3 scripts/check-masks.py
nice -n 15 python3 scripts/check-decision-guards.py
nice -n 15 python3 scripts/check-arithmetic.py
nice -n 15 python3 scripts/check-lower-first-clamp.py
nice -n 15 python3 scripts/check-equal-clamp.py
nice -n 15 python3 scripts/check-free-clamp.py
nice -n 15 python3 scripts/check-attrs.py
nice -n 15 python3 scripts/check-adapter_flow.py
nice -n 15 python3 scripts/check-argument_borrows.py
nice -n 15 python3 scripts/check-attribute_docs.py
nice -n 15 python3 scripts/check-branch_forms.py
nice -n 15 python3 scripts/check-future_calls.py
nice -n 15 python3 scripts/check-item_contracts.py
nice -n 15 python3 scripts/check-struct-field-names.py
nice -n 15 python3 scripts/check-iterator_ends.py
nice -n 15 python3 scripts/check-macro_boundaries.py
nice -n 15 python3 scripts/check-numeric_patterns.py
nice -n 15 python3 scripts/check-float-match-fallback.py
nice -n 15 python3 scripts/check-ownership_views.py
nice -n 15 python3 scripts/check-policy_settings.py
nice -n 15 python3 scripts/check-recursive_calls.py
nice -n 15 python3 scripts/check-regular_expressions.py
nice -n 15 python3 scripts/check-sequence_calls.py
nice -n 15 python3 scripts/check-standard_values.py
nice -n 15 python3 scripts/check-synchronization.py
nice -n 15 python3 scripts/check-system_calls.py
nice -n 15 python3 scripts/check-child-branches.py
nice -n 15 python3 scripts/check-text_operations.py
nice -n 15 python3 scripts/check-trait_contracts.py
nice -n 15 python3 scripts/check-get-unwrap.py
nice -n 15 python3 scripts/check-ignored-unit-patterns.py
nice -n 15 python3 scripts/check-inline-modules.py
nice -n 15 python3 scripts/check-assert-messages.py
nice -n 15 python3 scripts/check-ref-option.py
nice -n 15 python3 scripts/check-std-instead-of-alloc.py
nice -n 15 python3 scripts/check-std-instead-of-core.py
nice -n 15 python3 scripts/check-capacity-zero.py
nice -n 15 python3 scripts/check-significant-drop-in-scrutinee.py
nice -n 15 python3 scripts/check-guard-assignment.py
nice -n 15 python3 scripts/check-float-constants.py
nice -n 15 python3 scripts/check-float-cmp.py
nice -n 15 python3 scripts/check-float-assertions.py
nice -n 15 python3 scripts/check-float-arrays.py
nice -n 15 python3 scripts/check-guard-condition.py
nice -n 15 python3 scripts/check-guard-return.py
nice -n 15 python3 scripts/check-msrv-macro.py
nice -n 15 python3 scripts/check-msrv-indirect.py
nice -n 15 python3 scripts/check-stable-path.py
nice -n 15 python3 scripts/check-stable-method.py
nice -n 15 python3 scripts/check-version_policy.py
nice -n 15 python3 scripts/check-api_types.py
nice -n 15 python3 scripts/check-key-fields.py
nice -n 15 python3 scripts/check-key-demand.py
nice -n 15 python3 scripts/check-closure_values.py
nice -n 15 python3 scripts/check-async-capture.py
nice -n 15 python3 scripts/check-container_idioms.py
nice -n 15 python3 scripts/check-operation-guards.py
nice -n 15 python3 scripts/check-control_paths.py
nice -n 15 python3 scripts/check-late-init.py
nice -n 15 python3 scripts/check-redundant-else.py
nice -n 15 python3 scripts/check-never-branches.py
nice -n 15 python3 scripts/check-format-impls.py
nice -n 15 python3 scripts/check-multiple-inherent-impl.py
nice -n 15 python3 scripts/check-iter_loops.py
nice -n 15 python3 scripts/check_manual_pop_if.py
nice -n 15 python3 scripts/check-iter_streams.py
nice -n 15 python3 scripts/check-eager-clone.py
nice -n 15 python3 scripts/check-unwrap-default.py
nice -n 15 python3 scripts/check-option-unit.py
nice -n 15 python3 scripts/check-iter-bounds.py
nice -n 15 python3 scripts/check-min-max-bounds.py
nice -n 15 python3 scripts/check-self-convention.py
nice -n 15 python3 scripts/check-wrapped-pointer.py
nice -n 15 python3 scripts/check-impossible-bounds.py
nice -n 15 python3 scripts/check-projected-borrows.py
nice -n 15 python3 scripts/check-mut-mut.py
nice -n 15 python3 scripts/check-nonzero-operators.py
nice -n 15 python3 scripts/check-slice-bytes.py
nice -n 15 python3 scripts/check-default-fields.py
nice -n 15 python3 scripts/check-entry-defaults.py
nice -n 15 python3 scripts/check-iter-kv-map.py
nice -n 15 python3 scripts/check-search-position.py
nice -n 15 python3 scripts/check-search-find-none.py
nice -n 15 python3 scripts/check-search-string.py
nice -n 15 python3 scripts/check-maybe_flow.py
nice -n 15 python3 scripts/check-manual-filter.py
nice -n 15 python3 scripts/check-unwrap-fallbacks.py
nice -n 15 python3 scripts/check-memory_init.py
nice -n 15 python3 scripts/check-move_bits.py
nice -n 15 python3 scripts/check-number_types.py
nice -n 15 python3 scripts/check-bits-alias.py
nice -n 15 python3 scripts/check-legacy-numeric.py
nice -n 15 python3 scripts/check-range_math.py
nice -n 15 python3 scripts/check-raw_api.py
nice -n 15 python3 scripts/check-ptr-as-ptr.py
nice -n 15 python3 scripts/check-rust_flow.py
nice -n 15 python3 scripts/check-rust_names.py
nice -n 15 python3 scripts/check-rust_unused.py
nice -n 15 python3 scripts/check-rust_values.py
nice -n 15 python3 scripts/check-text_patterns.py
nice -n 15 python3 scripts/check-slice-chains.py
nice -n 15 python3 scripts/check-transmute_refs.py
nice -n 15 python3 scripts/check-unit_calls.py
nice -n 15 python3 scripts/check-unit-demand.py
nice -n 15 python3 scripts/check-constructor-demand.py
nice -n 15 python3 scripts/check-assignments.py
nice -n 15 python3 scripts/check-complexity.py
nice -n 15 python3 scripts/check-control_flow.py
nice -n 15 python3 scripts/check-rule-boundaries.py
nice -n 15 python3 scripts/check-cow-owned.py
nice -n 15 python3 scripts/check-owned-split.py
nice -n 15 python3 scripts/check_lazy_value_waveh.py
nice -n 15 python3 scripts/check_lazy_apis_waveh.py
nice -n 15 python3 scripts/check-trait-coercion.py
nice -n 15 python3 scripts/check-constructor-visibility.py
nice -n 15 python3 scripts/check-doc_sections.py
nice -n 15 python3 scripts/check-doc_text.py
nice -n 15 python3 scripts/check-file_options.py
nice -n 15 python3 scripts/check-format_calls.py
nice -n 15 python3 scripts/check-literal-formatting-args.py
nice -n 15 python3 scripts/check-debug-output.py
nice -n 15 python3 scripts/check-iterator_maps.py
nice -n 15 python3 scripts/check-needless-for-each.py
nice -n 15 python3 scripts/check-needless-collect.py
nice -n 15 python3 scripts/check-collect-loop.py
nice -n 15 python3 scripts/check-collect-option-edits.py
nice -n 15 python3 scripts/check-option-matches.py
nice -n 15 python3 scripts/check-fallback-arguments.py
nice -n 15 python3 scripts/check-reference-matches.py
nice -n 15 python3 scripts/check-cast-const-edits.py
nice -n 15 python3 scripts/check-filter-lifetime.py
nice -n 15 python3 scripts/check-volatile-composites.py
nice -n 15 python3 scripts/check-volatile-enums.py
nice -n 15 python3 scripts/check-iterator_steps.py
nice -n 15 python3 scripts/check-lengths.py
nice -n 15 python3 scripts/check-len-zero.py
nice -n 15 python3 scripts/check-expect-messages.py
nice -n 15 python3 scripts/check-primitive-sort.py
nice -n 15 python3 scripts/check-matching.py
nice -n 15 python3 scripts/check-naming.py
nice -n 15 python3 scripts/check-result-wraps.py
nice -n 15 python3 scripts/check-wrap-exits.py
nice -n 15 python3 scripts/check-operators.py
nice -n 15 python3 scripts/check-options.py
nice -n 15 python3 scripts/check-ownership.py
nice -n 15 python3 scripts/check-pointers.py
nice -n 15 python3 scripts/check-string_calls.py
nice -n 15 python3 scripts/check-trait_impls.py
nice -n 15 python3 scripts/check-trait_methods.py
nice -n 15 python3 scripts/check-vectors.py
nice -n 15 python3 scripts/check-bindings.py
nice -n 15 python3 scripts/check-binding-primary-spans.py
nice -n 15 python3 scripts/check-bools.py
nice -n 15 python3 scripts/check-boolean-predicates.py
nice -n 15 python3 scripts/check-branches.py
nice -n 15 python3 scripts/check-swapped-branches.py
nice -n 15 python3 scripts/check-cfg.py
nice -n 15 python3 scripts/check-docs.py
nice -n 15 python3 scripts/check-floating.py
nice -n 15 python3 scripts/check-floating-msrv.py
nice -n 15 python3 scripts/check-items.py
nice -n 15 python3 scripts/check-outside-test.py
nice -n 15 python3 scripts/check-test-prefix.py
nice -n 15 python3 scripts/check-layout.py
nice -n 15 python3 scripts/check-numbers.py
nice -n 15 python3 scripts/check-patterns.py
nice -n 15 python3 scripts/check-write-only.py
nice -n 15 python3 scripts/check-discarded-read.py
nice -n 15 python3 scripts/check-array-matches.py
nice -n 15 python3 scripts/check-print.py
nice -n 15 python3 scripts/check-forward-debug.py
nice -n 15 python3 scripts/check-ranges.py
nice -n 15 python3 scripts/check-range-arguments.py
nice -n 15 python3 scripts/check-returns.py
nice -n 15 python3 scripts/check-signatures.py
nice -n 15 python3 scripts/check-strings.py
nice -n 15 python3 scripts/check-string-add-pair.py
nice -n 15 python3 scripts/check-raw-hash-edits.py
nice -n 15 python3 scripts/check-ascii-literal.py
nice -n 15 python3 scripts/check-ascii-comparisons.py
nice -n 15 python3 scripts/check-nfc.py
nice -n 15 python3 scripts/check-types.py
nice -n 15 python3 scripts/check-unwraps.py
nice -n 15 python3 scripts/check-checked-unwrap.py
nice -n 15 python3 scripts/check-fmt-panicking-unwrap.py
nice -n 15 python3 scripts/check-compound-result-unwrap.py
nice -n 15 python3 scripts/check-question-propagation.py
nice -n 15 python3 scripts/check-question-mark-tail.py
nice -n 15 python3 scripts/check-question-mark-iflet.py
nice -n 15 python3 scripts/check-question-mark-result.py
nice -n 15 python3 scripts/check-question-mark-is-none.py
nice -n 15 python3 scripts/check-question-mark-option-match.py
nice -n 15 python3 scripts/check-question-mark-result-match.py
nice -n 15 python3 scripts/check-lazy-bool-then.py
nice -n 15 python3 scripts/check-visibility.py
nice -n 15 python3 scripts/check-cfg-names.py
nice -n 15 python3 scripts/check-cfg-features.py
nice -n 15 python3 scripts/check-dead-functions.py
nice -n 15 python3 scripts/check-method-spelling.py
nice -n 15 python3 scripts/check-doc-broken-link.py
nice -n 15 python3 scripts/check-manual-assert.py
nice -n 15 python3 scripts/check-undocumented-unsafe-blocks.py
nice -n 15 python3 scripts/check-overlap.py
nice -n 15 python3 scripts/check-arm-values.py
nice -n 15 python3 scripts/compare-ui.py --both
nice -n 15 python3 scripts/check-changed-types.py
nice -n 15 python3 scripts/check-cache.py
nice -n 15 python3 scripts/check-methods.py
nice -n 15 python3 scripts/check-panic-context.py
nice -n 15 python3 scripts/check-runtime-panic.py
nice -n 15 python3 scripts/check-derives.py
nice -n 15 python3 scripts/check-macros.py
nice -n 15 python3 scripts/check-wildcards.py
nice -n 15 python3 scripts/check-lint.py wildcard_enum_match_arm
nice -n 15 python3 scripts/check-lint.py arithmetic_side_effects
nice -n 15 python3 scripts/check-float-arithmetic.py
nice -n 15 python3 scripts/check-integer-methods.py
nice -n 15 python3 scripts/check-integer-operator-methods.py
nice -n 15 python3 scripts/check-nested-arithmetic.py
nice -n 15 python3 scripts/check-wrapping.py
nice -n 15 python3 scripts/check-widening.py
nice -n 15 python3 scripts/check-identity.py
nice -n 15 python3 scripts/check-lossless.py
nice -n 15 python3 scripts/check-redundant-pointer-casts.py
nice -n 15 python3 scripts/check-cache-matrix.py
nice -n 15 python3 scripts/check-indexing.py
nice -n 15 python3 scripts/check-map-key.py
nice -n 15 python3 scripts/check-index-context.py
nice -n 15 python3 scripts/check-iterator.py
nice -n 15 python3 scripts/check-float-casts.py
nice -n 15 python3 scripts/check-unnecessary-cast-float.py
nice -n 15 python3 scripts/check-borrow-pattern.py
nice -n 15 python3 scripts/check-equal-assertions.py
nice -n 15 python3 scripts/check-cast-receivers.py
nice -n 15 python3 scripts/check-template-casts.py
nice -n 15 python3 scripts/check-custom-index.py
nice -n 15 python3 scripts/check-index-expect.py
nice -n 15 python3 scripts/check-integer-casts.py
nice -n 15 python3 scripts/check-lossless-casts.py
nice -n 15 python3 scripts/check-map-default.py
nice -n 15 python3 scripts/check-macro-map-fallback.py
nice -n 15 python3 scripts/check-cast-demand.py
nice -n 15 python3 scripts/check-division.py
nice -n 15 python3 scripts/check-empty-const.py
nice -n 15 python3 scripts/check-const-empty.py
nice -n 15 python3 scripts/check-empty-enums.py
nice -n 15 python3 scripts/check-closure-err.py
nice -n 15 python3 scripts/check-result-aliases.py
nice -n 15 python3 scripts/check-typed-op-ref.py
nice -n 15 python3 scripts/check-format-counts.py
nice -n 15 python3 scripts/check-div-ref.py
nice -n 15 python3 scripts/check-div-ceil-paths.py
nice -n 15 python3 scripts/check-div-ceil-multiple.py
nice -n 15 python3 scripts/check-div-ceil-negative.py
nice -n 15 python3 scripts/check-modulo-integral.py
nice -n 15 python3 scripts/check-integer-division-remainder-used.py
nice -n 15 python3 scripts/check-lazy-deref.py
nice -n 15 python3 scripts/check-lazy-aggregate.py
nice -n 15 python3 scripts/check-mode-cache.py
nice -n 15 python3 scripts/check-semantic-metrics.py
nice -n 15 python3 scripts/check-scanner-metrics.py
nice -n 15 python3 scripts/check-query-reuse.py
nice -n 15 python3 scripts/check-worker-session.py
nice -n 15 python3 scripts/check-database.py
nice -n 15 python3 scripts/check-map-fallback.py
nice -n 15 python3 scripts/check-result-map-or-bool.py
nice -n 15 python3 scripts/check-string-slice.py
nice -n 15 python3 scripts/check-inference.py
nice -n 15 python3 scripts/check-debug-borrows.py
nice -n 15 python3 scripts/check-generic-by-value.py
nice -n 15 python3 scripts/check-unnecessary-to-owned.py
nice -n 15 python3 scripts/check-numeric-fallback.py
nice -n 15 python3 scripts/check-module-files.py
nice -n 15 python3 scripts/check-variant-tuples.py
nice -n 15 python3 scripts/check-error-mapping.py
nice -n 15 python3 scripts/check-record-updates.py
nice -n 15 python3 scripts/check-record-source.py
nice -n 15 python3 scripts/check-policy.py
nice -n 15 python3 scripts/check-lifetimes.py
nice -n 15 python3 scripts/check-needless-borrow.py
nice -n 15 python3 scripts/check-replay.py
nice -n 15 python3 scripts/check-target-occurrences.py
nice -n 15 python3 scripts/check-cast-widths.py
nice -n 15 python3 scripts/check-sign-loss.py
nice -n 15 python3 scripts/check-bounds.py
nice -n 15 python3 scripts/check-enum-casts.py
nice -n 15 python3 scripts/check-equal.py
nice -n 15 python3 scripts/check-scalar-equal.py
nice -n 15 python3 scripts/check-qualified-clone.py
nice -n 15 python3 scripts/check-sign-arithmetic.py
nice -n 15 python3 scripts/check-wrapping-powers.py
nice -n 15 python3 scripts/check-checked-powers.py
nice -n 15 python3 scripts/check-forwarding.py
nice -n 15 python3 scripts/check-conditions.py
nice -n 15 python3 scripts/check-field-names.py
nice -n 15 python3 scripts/check-field-scoped-visibility-modifiers.py
nice -n 15 python3 scripts/check-public-underscore-fields.py
nice -n 15 python3 scripts/check-excessive-bool-parameters.py
nice -n 15 python3 scripts/check-template-fields.py
nice -n 15 python3 scripts/check-profiles.py
nice -n 15 python3 scripts/check-levels.py
nice -n 15 python3 scripts/check-default-selectors.py
nice -n 15 python3 scripts/check-profile-casts.py
nice -n 15 python3 scripts/check-profile-forwarding.py
nice -n 15 python3 scripts/check-map-identity.py
nice -n 15 python3 scripts/check-trait-duplication-in-bounds.py
nice -n 15 python3 scripts/check-multiple-unsafe-ops-per-block.py
nice -n 15 python3 scripts/check-implicit-return-loop-returns.py
nice -n 15 python3 scripts/check-assigning-clones.py
nice -n 15 python3 scripts/check-deref-clone.py
nice -n 15 python3 scripts/check-clone-move.py
nice -n 15 python3 scripts/check-clone-source.py
nice -n 15 python3 scripts/check-async-io-amount.py
nice -n 15 python3 scripts/check-needless-borrows-for-generic-args-temporary.py
nice -n 15 python3 scripts/check-path-literals.py
nice -n 15 python3 scripts/check-cell-projection-const.py
nice -n 15 python3 scripts/check-assign-standard.py
nice -n 15 python3 scripts/check-fn-to-numeric-casts.py
nice -n 15 python3 scripts/check-map-identity-structs.py
nice -n 15 python3 scripts/check-manual-abs-diff.py
nice -n 15 python3 scripts/check-manual-saturating-128.py
nice -n 15 python3 scripts/check-map-err-identity.py
nice -n 15 python3 scripts/check-obfuscated-bool-then.py
nice -n 15 python3 scripts/check-boolean-receiver.py
nice -n 15 python3 scripts/check-manual-option-as-slice.py
nice -n 15 python3 scripts/check-fn-to-numeric-cast-any.py
nice -n 15 python3 scripts/check-redundant-iter-cloned-reads.py
nice -n 15 python3 scripts/check-format-tag.py
nice -n 15 python3 scripts/check-clear-with-drain.py
nice -n 15 python3 scripts/check-clone-on-ref-ptr.py
nice -n 15 python3 scripts/check-mut-param.py
nice -n 15 python3 scripts/check-must-flow.py
nice -n 15 python3 scripts/check-ptr-constness.py
nice -n 15 python3 scripts/check-inferred-pointer.py
nice -n 15 python3 scripts/check-ptr-offset-by-literal.py
nice -n 15 python3 scripts/check-slice-vec.py
nice -n 15 python3 scripts/check-cloned-selector.py
nice -n 15 python3 scripts/check-inspect-map.py
nice -n 15 python3 scripts/check-map-ident.py
nice -n 15 python3 scripts/check-chunk-const.py
nice -n 15 python3 scripts/check-negpair.py
nice -n 15 python3 scripts/check-asynctrait.py
nice -n 15 python3 scripts/check-result-ident.py
nice -n 15 python3 scripts/check-fill-array.py
nice -n 15 python3 scripts/check-push-const.py
nice -n 15 python3 scripts/check-bytes-len.py
nice -n 15 python3 scripts/check-extern-abi.py
nice -n 15 python3 scripts/check-where-assoc.py
nice -n 15 python3 scripts/check-field-deref.py
nice -n 15 python3 scripts/check-doc-fragments.py
nice -n 15 python3 scripts/check-drop-trait.py
nice -n 15 python3 scripts/check-nan-compare.py
nice -n 15 python3 scripts/check-paren-macro.py
nice -n 15 python3 scripts/check-implicit-return.py
nice -n 15 python3 scripts/check-fallible-identity.py
nice -n 15 python3 scripts/check-unused-async-trait-impl.py
nice -n 15 python3 scripts/check-suspicious-operation-groupings.py
nice -n 15 python3 scripts/check-needless-pass-by-ref-mut.py
nice -n 15 python3 scripts/check-mut-receiver.py
nice -n 15 python3 scripts/check-pattern-equality.py
nice -n 15 python3 scripts/check-pattern-type-mismatch.py
nice -n 15 python3 scripts/check-debug-assert-with-mut-call.py
nice -n 15 python3 scripts/check-unnecessary-trailing-comma.py
nice -n 15 python3 scripts/check-used-underscore-binding.py
nice -n 15 python3 scripts/check-fields-and-exits.py
nice -n 15 python3 scripts/check-diverging-else.py
nice -n 15 python3 scripts/check-or-fun-call.py
nice -n 15 python3 scripts/check-cast-length.py
nice -n 15 python3 scripts/check-pattern-shadow.py
nice -n 15 python3 scripts/check-redundant-pub-crate.py
nice -n 15 python3 scripts/check-unchecked-time-subtraction.py
nice -n 15 python3 scripts/check-rc-buffer.py
nice -n 15 python3 scripts/check-method-forwarding.py
nice -n 15 python3 scripts/check-primitive-methods.py
nice -n 15 python3 scripts/check-endian-bytes.py
nice -n 15 python3 scripts/check-resolved.py
nice -n 15 python3 scripts/check-iterator-arguments.py
nice -n 15 python3 scripts/check-edition-iter.py
nice -n 15 python3 scripts/check-borrow-receivers.py
nice -n 15 python3 scripts/check-nested-lifetimes.py
nice -n 15 python3 scripts/check-macro-reexports.py
nice -n 15 python3 scripts/check-macro-divisor.py
nice -n 15 python3 scripts/check-discarded-child.py
nice -n 15 python3 scripts/check-special-module.py
nice -n 15 python3 scripts/check-inferred-cast-controls.py
nice -n 15 python3 scripts/check-as-ptr-cast-mut.py
nice -n 15 python3 scripts/check-never-calls.py
nice -n 15 python3 scripts/check-unchecked-sibling.py
nice -n 15 python3 scripts/check-zero-repeat-side-effects.py
nice -n 15 python3 scripts/check-wrapped-bool.py
nice -n 15 python3 scripts/check-marked-format-specs-controls.py
nice -n 15 python3 scripts/check-replace-box-fields.py
nice -n 15 python3 scripts/check-positional-names.py
nice -n 15 python3 scripts/check-function-item-casts.py
nice -n 15 python3 scripts/check-implicit-iter.py
nice -n 15 python3 scripts/check-function-item-references.py
nice -n 15 python3 scripts/check-c-void-returns.py
nice -n 15 python3 scripts/check-manual-fill-edits.py
nice -n 15 python3 scripts/check-partial-ord-edits.py
nice -n 15 python3 scripts/check-clone-from-edits.py
nice -n 15 python3 scripts/check-format-push-string.py
nice -n 15 python3 scripts/check-return-and-then.py
nice -n 15 python3 scripts/check-break-return.py
nice -n 15 python3 scripts/check-while-iterator-edit.py
nice -n 15 python3 scripts/check-iter-over-hash-type.py
nice -n 15 python3 scripts/check-if-then-some-else-none.py
nice -n 15 python3 scripts/check-explicit-iter-loop.py
nice -n 15 python3 scripts/check-explicit-into-iter-loop.py
nice -n 15 python3 scripts/check-file-extension-comparisons.py
nice -n 15 python3 scripts/check-collapsible-if-edits.py
nice -n 15 python3 scripts/check-inline-trait-bounds.py
nice -n 15 python3 scripts/check-identity-multiply-edits.py
nice -n 15 python3 scripts/check-cargo-docsrs.py
nice -n 15 python3 scripts/check-dormant-tuple-items.py
nice -n 15 python3 scripts/check-unreachable-after-item.py
nice -n 15 python3 scripts/check-div-ceil-package-msrv.py
nice -n 15 python3 scripts/check-inner-test-cfg.py
nice -n 15 python3 scripts/check-manual-assert-eq.py
nice -n 15 python3 scripts/check-doc-lazy-continuations.py
nice -n 15 python3 scripts/check-trait-impl-lifetime.py
nice -n 15 python3 scripts/check-derivable-enum-msrv.py
nice -n 15 python3 scripts/check-nonnull-unchecked-on-box-ptr.py
nice -n 15 python3 scripts/check-copy-iterator.py
nice -n 15 python3 scripts/check-tuple-array-conversions.py
nice -n 15 python3 scripts/check-tuple-array-bindings.py
nice -n 15 python3 scripts/check-manual-midpoint.py
