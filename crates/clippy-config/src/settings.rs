use std::collections::BTreeMap;
use serde::Deserialize;

/// Clippy TOML wire fields. Unknown keys remain visible to the caller.
#[derive(Debug, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Settings {
    pub msrv: Option<String>,
    pub recursive_self_in_type_definitions: bool,
    pub too_many_arguments_threshold: u64,
    pub max_fn_params_bools: u64,
    pub min_ident_chars_threshold: u64,
    pub min_ident_chars_lint_trait_impl: bool,
    pub allowed_idents_below_min_chars: Vec<String>,
    pub too_many_lines_threshold: u64,
    pub type_complexity_threshold: u64,
    pub max_suggested_slice_pattern_length: u64,
    pub array_size_threshold: u64,
    pub large_error_threshold: u64,
    pub cognitive_complexity_threshold: u64,
    pub enum_variant_size_threshold: u64,
    pub allow_unwrap_in_tests: bool,
    pub allow_expect_in_tests: bool,
    pub allow_panic_in_tests: bool,
    pub allow_dbg_in_tests: bool,
    pub allow_print_in_tests: bool,
    pub allow_indexing_slicing_in_tests: bool,
    pub suppress_restriction_lint_in_const: bool,
    pub allow_unwrap_in_consts: bool,
    pub allow_expect_in_consts: bool,
    pub avoid_breaking_exported_api: bool,
    pub allow_comparison_to_zero: bool,
    pub arithmetic_side_effects_allowed: Vec<String>,
    pub disallowed_methods: Vec<Restriction>,
    pub disallowed_macros: Vec<Restriction>,
    pub disallowed_types: Vec<Restriction>,
    pub disallowed_fields: Vec<Restriction>,
    pub await_holding_invalid_types: Vec<Restriction>,
    pub enforced_import_renames: Vec<EnforcedImportRename>,
    pub excessive_nesting_threshold: u64,
    #[serde(skip)]
    pub policy_changed: bool,
    #[serde(flatten)]
    pub unhandled: BTreeMap<String, toml::Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            msrv: None,
            recursive_self_in_type_definitions: true,
            too_many_arguments_threshold: 7,
            max_fn_params_bools: 3,
            min_ident_chars_threshold: 1,
            min_ident_chars_lint_trait_impl: false,
            allowed_idents_below_min_chars: ["i", "j", "x", "y", "z", "w", "n"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            too_many_lines_threshold: 100,
            type_complexity_threshold: 250,
            max_suggested_slice_pattern_length: 3,
            array_size_threshold: 16 * 1024,
            large_error_threshold: 128,
            cognitive_complexity_threshold: 25,
            enum_variant_size_threshold: 200,
            allow_unwrap_in_tests: false,
            allow_expect_in_tests: false,
            allow_panic_in_tests: false,
            allow_dbg_in_tests: false,
            allow_print_in_tests: false,
            allow_indexing_slicing_in_tests: false,
            suppress_restriction_lint_in_const: false,
            allow_unwrap_in_consts: true,
            allow_expect_in_consts: true,
            avoid_breaking_exported_api: true,
            allow_comparison_to_zero: true,
            arithmetic_side_effects_allowed: Vec::new(),
            disallowed_methods: Vec::new(),
            disallowed_macros: Vec::new(),
            disallowed_types: Vec::new(),
            disallowed_fields: Vec::new(),
            await_holding_invalid_types: Vec::new(),
            enforced_import_renames: Vec::new(),
            excessive_nesting_threshold: 0,
            policy_changed: false,
            unhandled: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EnforcedImportRename {
    pub path: String,
    pub rename: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(from = "Entry")]
pub struct Restriction {
    pub path: String,
    pub reason: Option<String>,
    pub replacement: Option<String>,
    pub allow_invalid: bool,
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Entry {
    Plain(String),
    Details {
        path: String,
        reason: Option<String>,
        replacement: Option<String>,
        #[serde(default, rename = "allow-invalid")]
        allow_invalid: bool,
    },
}

impl From<Entry> for Restriction {
    fn from(entry: Entry) -> Self {
        match entry {
            Entry::Plain(path) => Self {
                path,
                reason: None,
                replacement: None,
                allow_invalid: false,
            },
            Entry::Details {
                path,
                reason,
                replacement,
                allow_invalid,
            } => Self {
                path,
                reason,
                replacement,
                allow_invalid,
            },
        }
    }
}

impl Settings {
    /// Mark policy changes so edited scans reconsider unchanged source sites.
    #[must_use]
    pub fn additions(&self, base: &Self) -> Self {
        fn same_paths(left: &[Restriction], right: &[Restriction]) -> bool {
            left.len() == right.len() && left.iter().zip(right).all(|(a, b)| a.path == b.path)
        }
        fn added(current: &[Restriction], previous: &[Restriction]) -> Vec<Restriction> {
            current
                .iter()
                .filter(|entry| !previous.iter().any(|old| old.path == entry.path))
                .cloned()
                .collect()
        }
        Self {
            disallowed_methods: added(&self.disallowed_methods, &base.disallowed_methods),
            disallowed_types: added(&self.disallowed_types, &base.disallowed_types),
            disallowed_fields: added(&self.disallowed_fields, &base.disallowed_fields),
            await_holding_invalid_types: added(
                &self.await_holding_invalid_types,
                &base.await_holding_invalid_types,
            ),
            enforced_import_renames: self
                .enforced_import_renames
                .iter()
                .filter(|entry| !base.enforced_import_renames.contains(entry))
                .cloned()
                .collect(),
            excessive_nesting_threshold: self.excessive_nesting_threshold,
            max_fn_params_bools: self.max_fn_params_bools,
            min_ident_chars_threshold: self.min_ident_chars_threshold,
            min_ident_chars_lint_trait_impl: self.min_ident_chars_lint_trait_impl,
            allowed_idents_below_min_chars: self.allowed_idents_below_min_chars.clone(),
            arithmetic_side_effects_allowed: self.arithmetic_side_effects_allowed.clone(),
            recursive_self_in_type_definitions: self.recursive_self_in_type_definitions,
            policy_changed: self.recursive_self_in_type_definitions
                != base.recursive_self_in_type_definitions
                || self.min_ident_chars_lint_trait_impl != base.min_ident_chars_lint_trait_impl
                || self.min_ident_chars_threshold != base.min_ident_chars_threshold
                || self.allowed_idents_below_min_chars != base.allowed_idents_below_min_chars
                || self.max_fn_params_bools != base.max_fn_params_bools
                || self.allow_comparison_to_zero != base.allow_comparison_to_zero
                || self.arithmetic_side_effects_allowed != base.arithmetic_side_effects_allowed
                || self.excessive_nesting_threshold != base.excessive_nesting_threshold
                || self.enforced_import_renames != base.enforced_import_renames
                || !same_paths(&self.disallowed_fields, &base.disallowed_fields)
                || !same_paths(
                    &self.await_holding_invalid_types,
                    &base.await_holding_invalid_types,
                ),
            disallowed_macros: added(&self.disallowed_macros, &base.disallowed_macros),
            ..Self::default()
        }
    }
}
