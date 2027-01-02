#[path = "../../good/src/fixture.rs"]
mod fixture;

fn describe(_: u32) -> whippy_lint_api::Descriptor {
    fixture::describe("example::marker")
}

fn inspect(
    request: whippy_lint_api::Request<'_>,
) -> Result<Vec<whippy_lint_api::Finding>, whippy_lint_api::Status> {
    fixture::inspect(request)
}

whippy_lint_api::export_lints!(describe, inspect);
