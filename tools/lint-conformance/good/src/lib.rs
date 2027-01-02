use whippy_lint_api::{Descriptor, Finding, Fix, Request, Status};

fn describe(_: u32) -> Descriptor {
    Descriptor {
        major: 1,
        minor: 0,
        required: 0,
        rules: 1,
        rule: "demo::marker".into(),
        schema: 1,
    }
}
fn inspect(request: Request<'_>) -> Result<Vec<Finding>, Status> {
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
    request
        .source
        .match_indices("TODO")
        .map(|(index, text)| {
            let end = index.checked_add(text.len()).ok_or(Status::Limit)?;
            Ok(Finding {
                start: u32::try_from(index).map_err(|_cause| Status::Limit)?,
                end: u32::try_from(end).map_err(|_cause| Status::Limit)?,
                message: "replace TODO".into(),
                replacement: "DONE".into(),
                fix: Fix::MachineApplicable,
            })
        })
        .collect()
}
whippy_lint_api::export_lints!(describe, inspect);
