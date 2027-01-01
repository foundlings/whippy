use std::collections::BTreeSet;
use super::{REGISTRY, Status};

#[test]
fn every_workspace_lint_and_log_family_has_an_unambiguous_status()
-> Result<(), Box<dyn std::error::Error>> {
    let mut required = BTreeSet::new();
    let source = include_str!("../../../../Cargo.toml");
    let policy: toml::Table = toml::from_str(source)?;
    let lints = policy
        .get("workspace")
        .and_then(|workspace| workspace.get("lints"))
        .ok_or("missing lint policy")?;
    for (tool, prefix) in [("rust", ""), ("clippy", "clippy::")] {
        for name in lints
            .get(tool)
            .and_then(toml::Value::as_table)
            .ok_or("missing lint table")?
            .keys()
        {
            required.insert(format!("{prefix}{name}"));
        }
    }
    assert!(required.contains("unsafe_code") && required.contains("clippy::unwrap_used"));
    required.extend(
        [
            "dead_code",
            "unused_imports",
            "unused_variables",
            "unreachable_patterns",
            "unfulfilled_lint_expectations",
            "clippy::clone_on_copy",
            "clippy::cast_possible_truncation",
            "clippy::out_of_bounds_indexing",
            "clippy::integer_division",
            "clippy::integer_division_remainder_used",
            "clippy::string_slice",
            "clippy::useless_conversion",
            "clippy::too_many_arguments",
            "clippy::needless_borrow",
            "clippy::redundant_closure",
            "clippy::needless_lifetimes",
            "clippy::needless_update",
            "clippy::large_enum_variant",
            "clippy::mod_module_files",
            "clippy::self_named_module_files",
            "clippy::disallowed_methods",
            "clippy::disallowed_macros",
            "clippy::disallowed_types",
        ]
        .map(String::from),
    );
    let mut seen = BTreeSet::new();
    for lint in REGISTRY {
        assert!(seen.insert(lint.name), "duplicate {}", lint.name);
        match lint.status {
            Status::Exact => {},
            Status::Partial { gap } | Status::Unsupported { gap } => {
                assert!(!gap.trim().is_empty(), "{}", lint.name);
                assert!(!gap.contains('\0'), "{} contains a NUL byte", lint.name);
            },
        }
    }
    for name in required {
        assert!(seen.contains(name.as_str()), "missing {name}");
    }
    Ok(())
}
