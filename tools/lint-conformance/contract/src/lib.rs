//! A two-rule pack with separately built admission failure variants.
use whippy_lint_api::{Descriptor, Finding, Request, Status};

fn id(index: u32) -> &'static str {
    if index == 0 {
        "pack::first"
    } else {
        "pack::second"
    }
}

fn describe(index: u32) -> Descriptor {
    Descriptor {
        major: 1,
        minor: 1,
        required: 2,
        rules: 2,
        rule: id(index).into(),
        schema: index.saturating_add(1),
    }
}

fn scan(_: Request<'_>) -> Result<Vec<Finding>, Status> {
    if let Some(path) = std::env::var_os("WHIPPY_CONTRACT_SENTINEL") {
        std::fs::write(path, b"unexpected scan").map_err(|_cause| Status::Invalid)?;
    }
    Err(Status::Unsupported)
}
whippy_lint_api::export_lints!(describe, scan);

#[cfg(all(not(feature = "missing"), feature = "layout"))]
#[stabby::export]
pub extern "C" fn whippy_contract_v1(_: u32) -> u32 {
    0
}

#[cfg(not(any(feature = "missing", feature = "layout")))]
#[stabby::export]
pub extern "C" fn whippy_contract_v1(index: u32) -> whippy_lint_api::Contract {
    use whippy_lint_api::{Contract, Scope, Baseline};
    let first = index == 0;
    Contract {
        id: id(index).into(),
        scope: if first { Scope::File } else { Scope::Workspace },
        baseline: if first {
            Baseline::Eligible
        } else {
            Baseline::Protected
        },
        schema: if cfg!(feature = "inconsistent") && !first {
            77
        } else {
            index.saturating_add(1)
        },
        required: if cfg!(feature = "unknown") {
            2 | (1 << 60)
        } else {
            2
        },
        inputs: if first { "path,source" } else { "workspace" }.into(),
        groups: if first {
            "demo::style"
        } else {
            "demo::correctness"
        }
        .into(),
    }
}
