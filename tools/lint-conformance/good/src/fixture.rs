use std::io::Write;
use whippy_lint_api::{Descriptor, Finding, Fix, Request, Status};

pub fn describe(rule: &'static str) -> Descriptor {
    Descriptor {
        major: 1,
        minor: 0,
        required: 0,
        rules: 1,
        rule: rule.into(),
        schema: 1,
    }
}

fn record_scan(path: &str) -> Result<(), Status> {
    let Some(log_path) = std::env::var_os("WHIPPY_FIXTURE_LOG") else {
        return Ok(());
    };
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .map_err(|_error| Status::Invalid)?;
    writeln!(log, "{} {path}", std::process::id()).map_err(|_error| Status::Invalid)
}

pub fn inspect(request: Request<'_>) -> Result<Vec<Finding>, Status> {
    record_scan(request.path.as_str())?;
    if request.rule != 0 {
        return Err(Status::Invalid);
    }
    if request.options.as_str() == "exercise-panic" {
        #[expect(
            clippy::panic,
            reason = "Exercise the ABI unwind barrier in a test library"
        )]
        {
            panic!("fixture panic");
        }
    }
    if request.options.as_str() == "bad-span" {
        let start = request.source.len().checked_add(1).ok_or(Status::Limit)?;
        let start = u32::try_from(start).map_err(|_error| Status::Limit)?;
        return Ok(vec![Finding {
            start,
            end: start,
            message: "invalid span".into(),
            replacement: String::new(),
            fix: Fix::MachineApplicable,
        }]);
    }
    request
        .source
        .match_indices("TODO")
        .map(|(index, text)| {
            let end = index.checked_add(text.len()).ok_or(Status::Limit)?;
            Ok(Finding {
                start: u32::try_from(index).map_err(|_error| Status::Limit)?,
                end: u32::try_from(end).map_err(|_error| Status::Limit)?,
                message: "replace TODO".into(),
                replacement: "DONE".into(),
                fix: Fix::MachineApplicable,
            })
        })
        .collect()
}
