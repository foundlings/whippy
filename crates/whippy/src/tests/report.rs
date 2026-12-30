use super::{Format, Outcome, Report, Scan, Scope, emit, human};
use crate::{diagnostic::SetupError, profile::Profile};
use std::{collections::BTreeSet, process::ExitCode};
use whippy_coverage::{Lint, REGISTRY, Status};

fn scan() -> Scan {
    Scan {
        traversal: None,
        evidence: None,
        expansion: None,
        diagnostic_counts: None,
        comparison: None,
        scope: Scope {
            members: 1,
            units: 1,
            parsed_visits: 1,
        },
        configuration_gaps: BTreeSet::new(),
        diagnostics: Vec::new(),
    }
}

fn verify(text: &str, rows: &[Lint]) {
    let exact = rows
        .iter()
        .filter(|row| matches!(row.status, Status::Exact))
        .count();
    let partial = rows
        .iter()
        .filter(|row| matches!(row.status, Status::Partial { .. }))
        .count();
    let unsupported = rows
        .iter()
        .filter(|row| matches!(row.status, Status::Unsupported { .. }))
        .count();
    let expected = format!(
        "{} registered lints, {exact} exact, {partial} partial, {unsupported} unsupported",
        rows.len()
    );
    assert_eq!(text.lines().filter(|line| *line == expected).count(), 1);
    for row in rows {
        if let Status::Partial { gap } | Status::Unsupported { gap } = row.status {
            assert!(
                text.lines()
                    .any(|line| line.contains(row.name) && line.contains(gap)),
                "{}",
                row.name
            );
        }
    }
}

#[test]
fn registered_counts_survive_empty_categories_and_setup_failures()
-> Result<(), Box<dyn std::error::Error>> {
    for (result, expected) in [
        (Ok(scan()), ExitCode::SUCCESS),
        (
            Err(SetupError::Arguments("--invalid".into())),
            ExitCode::from(2),
        ),
    ] {
        let mut output = Vec::new();
        assert_eq!(
            emit(result, Format::Human, Profile::Clippy, &mut output)?,
            expected
        );
        verify(std::str::from_utf8(&output)?, REGISTRY);
    }
    Ok(())
}

#[test]
fn report_counts_only_the_supplied_registry() -> Result<(), Box<dyn std::error::Error>> {
    const ROWS: &[Lint] = &[
        Lint {
            name: "a",
            status: Status::Exact,
        },
        Lint {
            name: "b",
            status: Status::Partial { gap: "gap b" },
        },
        Lint {
            name: "c",
            status: Status::Partial { gap: "gap c" },
        },
        Lint {
            name: "d",
            status: Status::Unsupported { gap: "gap d" },
        },
        Lint {
            name: "e",
            status: Status::Unsupported { gap: "gap e" },
        },
        Lint {
            name: "f",
            status: Status::Unsupported { gap: "gap f" },
        },
    ];
    let mut output = Vec::new();
    human(
        &Report {
            outcome: Outcome::Incomplete(scan()),
            coverage: ROWS,
        },
        &mut output,
    )?;
    verify(std::str::from_utf8(&output)?, ROWS);
    Ok(())
}
