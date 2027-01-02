use whippy_lint_api::{
    Fix, Request, Status,
    targets::{Target, Targeted},
};

pub(super) fn scan(request: Request<'_>, revision: u64) -> Result<Vec<Targeted>, Status> {
    let facts: serde_json::Value =
        serde_json::from_str(request.facts.as_str()).map_err(|_| Status::Invalid)?;
    let sources = facts.get("sources").ok_or(Status::Invalid)?;
    if sources.get("src/b.rs").and_then(|s| s.as_str()) != Some("// é\n") {
        return Ok(Vec::new());
    }
    let span = |file, start, end| Target::Span {
        revision,
        file,
        start,
        end,
    };
    let finding = |primary| Targeted {
        primary,
        related: vec![],
        message: "marker".into(),
        edit: None,
    };
    let mut rows = vec![
        finding(Target::Whole { revision, file: 0 }),
        finding(Target::Virtual),
        Targeted {
            primary: span(1, 3, 5),
            related: vec![span(0, 0, 2)],
            message: "marker".into(),
            edit: Some((Fix::MachineApplicable, "e".into())),
        },
    ];
    let mut last = finding(match request.options.as_str() {
        "unknown" => span(999, 0, 1),
        "stale" => Target::Whole {
            revision: revision.wrapping_sub(1),
            file: 0,
        },
        "split" => span(1, 3, 4),
        "conflict" => span(1, 2, 5),
        _ => span(1, 0, 2),
    });
    if request.options.as_str() == "conflict" {
        last.edit = Some((Fix::MachineApplicable, "x".into()));
    }
    rows.push(last);
    Ok(rows)
}
