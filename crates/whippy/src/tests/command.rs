use std::{
    ffi::OsString,
    fs,
    path::Path,
    process::{Command, ExitCode},
};
use serde_json::Value;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn project() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    fs::create_dir(dir.path().join("src"))?;
    fs::write(
        dir.path().join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'\n",
    )?;
    fs::write(
        dir.path().join("src/lib.rs"),
        "compile_error!(\"must not build\");",
    )?;
    assert!(
        Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(dir.path())
            .status()?
            .success()
    );
    Ok(dir)
}

fn json(root: &Path, expected: u8) -> Result<Value, Box<dyn std::error::Error>> {
    let mut out = Vec::new();
    let status = super::run(
        [
            root.as_os_str().to_owned(),
            OsString::from("--message-format=json"),
        ]
        .into_iter(),
        &mut out,
    )?;
    assert_eq!(status, ExitCode::from(expected));
    let report: Value = serde_json::from_slice(&out)?;
    let coverage = report
        .get("coverage")
        .and_then(Value::as_array)
        .ok_or("missing coverage")?;
    assert!(
        coverage
            .iter()
            .any(
                |row| row.get("name").and_then(Value::as_str) == Some("clippy::unwrap_used")
                    && row.get("status").is_some()
            )
    );
    assert!(coverage.iter().all(|row| {
        row.get("status").and_then(Value::as_str) != Some("unsupported")
            || row
                .get("gap")
                .and_then(Value::as_str)
                .is_some_and(|gap| !gap.is_empty())
    }));
    Ok(report)
}

#[test]
fn valid_syntax_is_incomplete_and_does_not_trigger_a_build() -> TestResult {
    let dir = project()?;
    let report = json(dir.path(), 3)?;
    assert_eq!(
        report.get("outcome").and_then(Value::as_str),
        Some("incomplete")
    );
    assert!(
        report
            .get("diagnostics")
            .and_then(Value::as_array)
            .is_some_and(Vec::is_empty)
    );
    assert!(!dir.path().join("target").exists());
    Ok(())
}

#[test]
fn accepts_workspace_wide_no_default_features_for_clean_scans() -> TestResult {
    let dir = project()?;
    let mut out = Vec::new();
    let status = super::run(
        [
            dir.path().as_os_str().to_owned(),
            OsString::from("--no-default-features"),
            OsString::from("--message-format=json"),
        ]
        .into_iter(),
        &mut out,
    )?;
    assert_eq!(
        status,
        ExitCode::from(3),
        "{}",
        String::from_utf8_lossy(&out)
    );
    assert!(!dir.path().join("target").exists());
    Ok(())
}

#[test]
fn no_default_selection_filters_required_targets_in_clean_and_served_scans() -> TestResult {
    let dir = project()?;
    let root = dir.path();
    fs::create_dir_all(root.join("helper/src"))?;
    fs::write(
        root.join("helper/Cargo.toml"),
        "[package]\nname='helper'\nversion='0.1.0'\nedition='2024'\n",
    )?;
    fs::write(root.join("helper/src/lib.rs"), "pub fn value() {}")?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'\nautobins=false\n[features]\ndefault=['tooling']\ntooling=['dep:helper']\n[dependencies]\nhelper={path='helper',optional=true}\n[[bin]]\nname='tools'\npath='src/tools.rs'\nrequired-features=['tooling']\n",
    )?;
    fs::write(root.join("src/tools.rs"), "fn main() {}")?;
    assert!(
        Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let scan_units = |features: Option<&str>| -> Result<u64, Box<dyn std::error::Error>> {
        let mut args = vec![
            root.as_os_str().to_owned(),
            OsString::from("--traversal-only"),
        ];
        if let Some(feature_flag) = features {
            args.push(OsString::from(feature_flag));
        }
        args.push(OsString::from("--message-format=json"));
        let mut out = Vec::new();
        let status = super::run(args.into_iter(), &mut out)?;
        assert_eq!(status, ExitCode::from(3));
        Ok(serde_json::from_slice::<Value>(&out)?
            .pointer("/scope/units")
            .and_then(Value::as_u64)
            .ok_or("missing unit count")?)
    };
    // Both libraries have normal and test units. The enabled binary adds two more.
    assert_eq!(scan_units(None)?, 6);
    assert_eq!(scan_units(Some("--no-default-features"))?, 4);
    let mut out = Vec::new();
    let status = super::run_with_input(
        [
            root.as_os_str().to_owned(),
            "--serve".into(),
            "--traversal-only".into(),
            "--no-default-features".into(),
        ]
        .into_iter(),
        &b"scan\nscan\n"[..],
        &mut out,
    )?;
    assert_eq!(status, ExitCode::from(3));
    let reports = serde_json::Deserializer::from_slice(&out)
        .into_iter::<Value>()
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(reports.len(), 2);
    assert!(
        reports
            .iter()
            .all(|report| { report.pointer("/scope/units").and_then(Value::as_u64) == Some(4) })
    );
    assert!(!root.join("target").exists());
    Ok(())
}

#[test]
fn setup_errors_include_coverage_and_their_code() -> TestResult {
    let dir = project()?;
    fs::write(dir.path().join("Cargo.toml"), "[package")?;
    let report = json(dir.path(), 2)?;
    assert_eq!(
        report
            .pointer("/diagnostics/0/code")
            .and_then(Value::as_str),
        Some("metadata")
    );
    Ok(())
}

#[test]
fn parse_errors_do_not_mask_missing_modules() -> TestResult {
    let dir = project()?;
    fs::write(dir.path().join("src/lib.rs"), "mod bad; mod absent;")?;
    fs::write(dir.path().join("src/bad.rs"), "// valid\nfn broken( {")?;
    let report = json(dir.path(), 1)?;
    let diagnostics = report
        .get("diagnostics")
        .and_then(Value::as_array)
        .ok_or("missing diagnostics")?;
    assert!(
        diagnostics
            .iter()
            .any(|d| d.get("code").and_then(Value::as_str) == Some("parse")
                && d.get("path").and_then(Value::as_str) == Some("src/bad.rs")
                && d.get("line").and_then(Value::as_u64) == Some(2))
    );
    assert!(diagnostics.iter().any(|d| {
        d.get("code").and_then(Value::as_str) == Some("inspect")
            && d.get("message")
                .and_then(Value::as_str)
                .is_some_and(|s| s.contains("absent.rs"))
    }));
    let mut out = Vec::new();
    assert_eq!(
        super::run(std::iter::once(dir.path().as_os_str().to_owned()), &mut out)?,
        ExitCode::FAILURE
    );
    let text = String::from_utf8(out)?;
    assert!(text.contains("error[parse]") && text.contains("--> src/bad.rs:2:"));
    assert!(text.contains("unsupported") && text.contains("clippy::unwrap_used"));
    Ok(())
}

#[test]
fn table_has_a_status_for_each_lint_and_bad_options_fail() -> TestResult {
    let mut table = Vec::new();
    assert_eq!(
        super::run(std::iter::once("--lint-status".into()), &mut table)?,
        ExitCode::SUCCESS
    );
    let text = String::from_utf8(table)?;
    for lint in whippy_coverage::REGISTRY {
        assert!(
            text.contains(&format!("| `{}` |", lint.name)),
            "{}",
            lint.name
        );
    }
    assert!(!text.contains('\0'));
    assert!(text.lines().any(|line| {
        line.starts_with("| `clippy::manual_c_str_literals` |") && line.contains(r"`\0` or `\x00`")
    }));
    let mut usage = Vec::new();
    assert_eq!(
        super::run(std::iter::once("--bad".into()), &mut usage)?,
        ExitCode::from(2)
    );
    assert!(String::from_utf8(usage)?.contains("--bad"));
    Ok(())
}

#[test]
fn reports_the_scope_before_deduplicating_files() -> TestResult {
    let dir = project()?;
    fs::write(
        dir.path().join("src/lib.rs"),
        "mod common; #[cfg(test)] mod only_tests;",
    )?;
    fs::write(dir.path().join("src/common.rs"), "")?;
    fs::write(dir.path().join("src/only_tests.rs"), "")?;
    let report = json(dir.path(), 3)?;
    assert_eq!(
        report.pointer("/scope/members").and_then(Value::as_u64),
        Some(1)
    );
    assert_eq!(
        report.pointer("/scope/units").and_then(Value::as_u64),
        Some(2)
    );
    assert_eq!(
        report
            .pointer("/scope/parsed_visits")
            .and_then(Value::as_u64),
        Some(5)
    );
    Ok(())
}

#[test]
fn inherited_untracked_lints_and_unknown_configuration_are_visible() -> TestResult {
    let dir = project()?;
    let manifest = dir.path().join("Cargo.toml");
    let mut source = fs::read_to_string(&manifest)?;
    source.push_str(
        "\n[workspace.lints.clippy]\nabsolute_paths='deny'\ndbg_macro='allow'\n[lints]\nworkspace=true\n",
    );
    fs::write(manifest, source)?;
    fs::write(
        dir.path().join("clippy.toml"),
        "too-many-arguments-threshold=5\ndisallowed-names=['example']\n",
    )?;
    let report = json(dir.path(), 3)?;
    let gaps = report
        .get("configuration_gaps")
        .and_then(Value::as_array)
        .ok_or("missing configuration gaps")?;
    assert!(
        gaps.iter()
            .any(|g| g.get("lint").and_then(Value::as_str) == Some("clippy::absolute_paths"))
    );
    assert!(
        gaps.iter()
            .all(|g| g.get("lint").and_then(Value::as_str) != Some("clippy::dbg_macro"))
    );
    assert!(
        gaps.iter()
            .any(|g| g.get("option").and_then(Value::as_str) == Some("disallowed-names"))
    );
    assert!(
        gaps.iter().all(
            |g| g.get("option").and_then(Value::as_str) != Some("too-many-arguments-threshold")
        )
    );
    Ok(())
}

#[test]
fn clippy_config_failure_is_not_a_clean_setup() -> TestResult {
    let dir = project()?;
    fs::write(
        dir.path().join("clippy.toml"),
        "too-many-arguments-threshold='invalid'",
    )?;
    let report = json(dir.path(), 2)?;
    assert_eq!(
        report
            .pointer("/diagnostics/0/code")
            .and_then(Value::as_str),
        Some("clippy_config_parse")
    );
    Ok(())
}

#[test]
fn active_directives_report_coverage_and_malformed_reasons() -> TestResult {
    let dir = project()?;
    fs::write(
        dir.path().join("src/lib.rs"),
        r#"
        #[cfg(any())] mod gone { #[deny(clippy::unimplemented)] #[allow(dead_code,reason=7)] fn ignored(){} }
        #[cfg_attr(test,expect(clippy::dbg_macro,reason="testing"))] fn f(){}
        #[cfg(test)] mod nested { #[allow(unused,reason=7)] fn bad(){} }
    "#,
    )?;
    let report = json(dir.path(), 1)?;
    let diagnostics = report
        .get("diagnostics")
        .and_then(Value::as_array)
        .ok_or("diagnostics")?;
    let [error] = diagnostics.as_slice() else {
        return Err("expected one active error".into());
    };
    assert_eq!(
        error.get("code").and_then(Value::as_str),
        Some("lint_attribute")
    );
    assert_eq!(error.get("mode").and_then(Value::as_str), Some("test"));
    assert_eq!(error.get("line").and_then(Value::as_u64), Some(4));
    let gaps = report
        .get("configuration_gaps")
        .and_then(Value::as_array)
        .ok_or("gaps")?;
    assert_eq!(
        gaps.iter()
            .filter_map(|gap| gap.get("lint")?.as_str())
            .collect::<Vec<_>>(),
        ["clippy::dbg_macro"]
    );
    Ok(())
}

#[test]
fn invalid_lint_directives_wait_for_their_owner_to_be_selected() -> TestResult {
    let dir = project()?;
    fs::write(
        dir.path().join("src/lib.rs"),
        r#"#[allow(unused, reason=7)] #[cfg(any())] pub fn hidden() {}
#[cfg(any())] #[allow(unused, reason=7)] pub fn hidden_too() {}
#[cfg_attr(any(), allow(unused, reason=7))] pub fn valid() {}
#[cfg(test)] #[allow(unused, reason=7)] pub fn reached() {}
"#,
    )?;
    let report = json(dir.path(), 1)?;
    let diagnostics = report
        .get("diagnostics")
        .and_then(Value::as_array)
        .ok_or("diagnostics")?;
    let [error] = diagnostics.as_slice() else {
        return Err(
            format!("expected one reachable lint attribute error, got {diagnostics:?}").into(),
        );
    };
    assert_eq!(
        error.get("code").and_then(Value::as_str),
        Some("lint_attribute")
    );
    assert_eq!(error.get("mode").and_then(Value::as_str), Some("test"));
    assert_eq!(error.get("line").and_then(Value::as_u64), Some(4));
    Ok(())
}

#[test]
fn session_emits_one_json_report_per_request_and_recovers() -> TestResult {
    let dir = project()?;
    let mut out = Vec::new();
    let status = super::run_with_input(
        [dir.path().as_os_str().to_owned(), "--serve".into()].into_iter(),
        &b"scan\nunknown\nscan\n"[..],
        &mut out,
    )?;
    assert_eq!(status, ExitCode::from(3));
    let reports = std::str::from_utf8(&out)?
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()?;
    let [first, error, last] = reports.as_slice() else {
        return Err("one response per request".into());
    };
    assert_eq!(
        first.get("outcome").and_then(Value::as_str),
        Some("incomplete")
    );
    assert_eq!(
        error.pointer("/diagnostics/0/code").and_then(Value::as_str),
        Some("arguments")
    );
    assert_eq!(first, last);
    assert!(!dir.path().join("target").exists());
    Ok(())
}

#[test]
fn base_selects_all_inclusions_and_falls_back_on_unknown_inputs() -> TestResult {
    let dir = project()?;
    let root = dir.path();
    let git = |args: &[&str]| -> Result<String, Box<dyn std::error::Error>> {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_AUTHOR_NAME", "fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .output()?;
        if !output.status.success() {
            return Err(String::from_utf8(output.stderr)?.into());
        }
        Ok(String::from_utf8(output.stdout)?.trim().to_owned())
    };
    git(&["init", "-q"])?;
    fs::write(
        root.join("src/lib.rs"),
        "mod shared; #[cfg(test)] mod only;",
    )?;
    fs::write(root.join("src/main.rs"), "mod shared; fn main() {}")?;
    fs::write(root.join("src/shared.rs"), "")?;
    fs::write(root.join("src/only.rs"), "")?;
    git(&["add", "Cargo.lock", "Cargo.toml", "src"])?;
    let tree = git(&["write-tree"])?;
    let base = git(&["commit-tree", &tree, "-m", "fixture"])?;
    let scan = |reference: &str, status: u8| -> Result<Value, Box<dyn std::error::Error>> {
        let mut out = Vec::new();
        let result = super::run(
            [
                root.as_os_str().to_owned(),
                "--message-format=json".into(),
                "--base".into(),
                reference.into(),
            ]
            .into_iter(),
            &mut out,
        )?;
        assert_eq!(result, ExitCode::from(status));
        Ok(serde_json::from_slice(&out)?)
    };
    let selected = || -> Result<u64, Box<dyn std::error::Error>> {
        scan(&base, 3)?
            .pointer("/comparison/selected_units")
            .and_then(Value::as_u64)
            .ok_or("missing base scope".into())
    };
    assert_eq!(selected()?, 0);
    fs::write(root.join("src/only.rs"), "fn test_only() {}")?;
    assert_eq!(selected()?, 1);
    let mut stream = Vec::new();
    let status = super::run_with_input(
        [
            root.as_os_str().to_owned(),
            "--serve".into(),
            "--traversal-only".into(),
            "--base".into(),
            base.clone().into(),
        ]
        .into_iter(),
        &b"scan\nscan\n"[..],
        &mut stream,
    )?;
    assert_eq!(status, ExitCode::from(3));
    let reports = serde_json::Deserializer::from_slice(&stream)
        .into_iter::<Value>()
        .collect::<Result<Vec<_>, _>>()?;
    let [cold, warm] = reports.as_slice() else {
        return Err("two scans".into());
    };
    assert_eq!(cold.get("comparison"), warm.get("comparison"));
    assert_eq!(
        cold.pointer("/scope/parsed_visits").and_then(Value::as_u64),
        Some(9)
    );
    assert_eq!(
        warm.pointer("/scope/parsed_visits").and_then(Value::as_u64),
        Some(3)
    );
    fs::write(root.join("src/shared.rs"), "fn both() {}")?;
    assert_eq!(selected()?, 4);
    fs::write(root.join("src/shared.rs"), "")?;
    fs::write(root.join("clippy.toml"), "")?;
    let fallback = scan(&base, 3)?;
    assert_eq!(
        fallback
            .pointer("/comparison/selected_units")
            .and_then(Value::as_u64),
        Some(4)
    );
    assert_eq!(
        fallback
            .pointer("/comparison/strategy")
            .and_then(Value::as_str),
        Some("full")
    );
    assert_eq!(
        scan("missing-base", 2)?
            .pointer("/diagnostics/0/code")
            .and_then(Value::as_str),
        Some("base_revision")
    );
    Ok(())
}

#[test]
fn unsupported_expectations_are_visible_and_never_reported_as_misses() -> TestResult {
    let dir = project()?;
    let src = dir.path().join("src");
    fs::write(
        src.join("lib.rs"),
        "#[expect(dead_code)] mod a; #[cfg(any())] #[expect(unused_variables)] mod b;",
    )?;
    fs::write(
        src.join("a.rs"),
        "#![expect(clippy::unwrap_used,reason=\"local\")]",
    )?;
    let report = json(dir.path(), 3)?;
    let gaps = report
        .get("configuration_gaps")
        .and_then(Value::as_array)
        .ok_or("gaps")?;
    let mut expected = gaps
        .iter()
        .filter(|gap| gap.get("kind").and_then(Value::as_str) == Some("unchecked_expectation"))
        .filter_map(|gap| gap.get("target")?.as_str())
        .collect::<Vec<_>>();
    expected.sort_unstable();
    assert_eq!(expected, ["clippy::unwrap_used", "dead_code"]);
    assert!(
        report
            .get("diagnostics")
            .and_then(Value::as_array)
            .is_some_and(Vec::is_empty)
    );
    Ok(())
}

#[test]
fn inherited_levels_cfg_and_expectations_apply_before_emission() -> TestResult {
    let dir = project()?;
    let manifest = dir.path().join("Cargo.toml");
    let mut source = fs::read_to_string(&manifest)?;
    source.push_str("\n[workspace.lints.rust]\nunsafe_code='deny'\n[lints]\nworkspace=true\n");
    fs::write(manifest, source)?;
    fs::write(
        dir.path().join("src/lib.rs"),
        r#"
        #[cfg(test)] mod a;
        #[allow(unsafe_code)] #[path="a.rs"] mod quiet;
        #[expect(unsafe_code)] #[path="a.rs"] mod expected;
    "#,
    )?;
    fs::write(
        dir.path().join("src/a.rs"),
        "#[cfg(any())] unsafe fn hidden() {}\n#[inline]\npub unsafe fn f() {}",
    )?;
    let report = json(dir.path(), 1)?;
    let diagnostics = report
        .get("diagnostics")
        .and_then(Value::as_array)
        .ok_or("diagnostics")?;
    let [first, second, finding] = diagnostics.as_slice() else {
        return Err("two repeated module paths and one active unallowed alias".into());
    };
    for (duplicate, line) in [(first, 3_u64), (second, 4_u64)] {
        assert_eq!(
            duplicate.get("code").and_then(Value::as_str),
            Some("clippy::duplicate_mod")
        );
        assert_eq!(
            duplicate.get("path").and_then(Value::as_str),
            Some("src/lib.rs")
        );
        assert_eq!(
            duplicate.get("severity").and_then(Value::as_str),
            Some("warning")
        );
        assert_eq!(duplicate.get("line").and_then(Value::as_u64), Some(line));
        assert_eq!(duplicate.get("column").and_then(Value::as_u64), Some(9));
    }
    assert_eq!(
        finding.get("code").and_then(Value::as_str),
        Some("unsafe_code")
    );
    assert_eq!(finding.get("module").and_then(Value::as_str), Some("a"));
    assert_eq!(finding.get("line").and_then(Value::as_u64), Some(3));
    assert_eq!(finding.get("column").and_then(Value::as_u64), Some(1));
    assert!(
        report
            .get("configuration_gaps")
            .and_then(Value::as_array)
            .ok_or("gaps")?
            .iter()
            .all(|gap| gap.get("target").and_then(Value::as_str) != Some("unsafe_code"))
    );
    Ok(())
}

#[test]
fn syntax_scan_does_not_require_external_resolution() -> TestResult {
    let dir = project()?;
    let manifest = dir.path().join("Cargo.toml");
    let mut contents = fs::read_to_string(&manifest)?;
    contents.push_str("\n[dependencies]\nwhippy_missing_offline_control='=99.99.99'\n");
    fs::write(manifest, contents)?;
    let report = json(dir.path(), 3)?;
    assert_eq!(
        report.pointer("/scope/units").and_then(Value::as_u64),
        Some(2)
    );
    assert!(
        report
            .get("configuration_gaps")
            .and_then(Value::as_array)
            .ok_or("gaps")?
            .iter()
            .any(|gap| gap.get("kind").and_then(Value::as_str) == Some("declared_features"))
    );
    Ok(())
}

#[test]
fn traversal_counts_physical_files_and_real_parses_without_running_lints() -> TestResult {
    let dir = project()?;
    let src = dir.path().join("src");
    fs::write(
        src.join("lib.rs"),
        "#![deny(unsafe_code)] unsafe fn f() {} mod a; mod b; #[path=\"./a.rs\"] mod alias;",
    )?;
    fs::write(src.join("a.rs"), "fn same(){}")?;
    fs::write(src.join("b.rs"), "fn same(){}")?;
    let mut out = Vec::new();
    let status = super::run_with_input(
        [
            dir.path().as_os_str().to_owned(),
            "--serve".into(),
            "--traversal-only".into(),
        ]
        .into_iter(),
        &b"scan\nscan\n"[..],
        &mut out,
    )?;
    assert_eq!(status, ExitCode::from(3));
    let reports = serde_json::Deserializer::from_slice(&out)
        .into_iter::<Value>()
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(reports.len(), 2);
    for (report, parses) in reports.iter().zip([2, 0]) {
        for (key, count) in [
            ("distinct_files", 3),
            ("syntax_keys", 2),
            ("parses", parses),
        ] {
            assert_eq!(
                report
                    .pointer(&format!("/traversal/{key}"))
                    .and_then(Value::as_u64),
                Some(count)
            );
        }
        assert_eq!(
            report
                .pointer("/scope/parsed_visits")
                .and_then(Value::as_u64),
            Some(8)
        );
        assert!(
            report
                .get("diagnostics")
                .and_then(Value::as_array)
                .is_some_and(Vec::is_empty)
        );
    }
    Ok(())
}

#[test]
fn changed_mode_checks_only_the_files_that_differ_and_refuses_an_unknown_base() -> TestResult {
    let dir = project()?;
    let root = dir.path();
    let git = |args: &[&str]| -> Result<String, Box<dyn std::error::Error>> {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_AUTHOR_NAME", "fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .output()?;
        if !output.status.success() {
            return Err(String::from_utf8(output.stderr)?.into());
        }
        Ok(String::from_utf8(output.stdout)?.trim().to_owned())
    };
    let repeated = "pub fn f(x: u8) -> u8 { match x { 1 => 0, 1 => 1, _ => 2 } }";
    git(&["init", "-q"])?;
    fs::write(root.join("src/lib.rs"), "pub mod kept; pub mod edited;")?;
    fs::write(root.join("src/kept.rs"), repeated)?;
    fs::write(root.join("src/edited.rs"), "")?;
    git(&["add", "Cargo.lock", "Cargo.toml", "src"])?;
    let tree = git(&["write-tree"])?;
    let base = git(&["commit-tree", &tree, "-m", "fixture"])?;
    fs::write(root.join("src/edited.rs"), repeated)?;
    let scan = |reference: &str| -> Result<(ExitCode, Value), Box<dyn std::error::Error>> {
        let mut out = Vec::new();
        let status = super::run(
            [
                root.as_os_str().to_owned(),
                OsString::from("--changed"),
                OsString::from(reference),
                OsString::from("--message-format=json"),
            ]
            .into_iter(),
            &mut out,
        )?;
        Ok((status, serde_json::from_slice(&out)?))
    };
    let (status, report) = scan(&base)?;
    assert_eq!(status, ExitCode::FAILURE);
    let mut sites = report
        .get("diagnostics")
        .and_then(Value::as_array)
        .ok_or("missing diagnostics")?
        .iter()
        .map(|row| {
            (
                row.get("path").and_then(Value::as_str),
                row.get("code").and_then(Value::as_str),
                row.get("column").and_then(Value::as_u64),
            )
        })
        .collect::<Vec<_>>();
    sites.sort_unstable();
    let edited = Some("src/edited.rs");
    assert_eq!(
        sites,
        [
            (edited, Some("clippy::match_overlapping_arm"), Some(35)),
            (edited, Some("unreachable_patterns"), Some(43)),
        ]
    );
    let (status, report) = scan("0123456789012345678901234567890123456789")?;
    assert_eq!(status, ExitCode::from(2));
    assert_eq!(
        report
            .pointer("/diagnostics/0/code")
            .and_then(Value::as_str),
        Some("unknown_base")
    );
    Ok(())
}
