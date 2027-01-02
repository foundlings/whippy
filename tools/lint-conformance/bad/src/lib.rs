use whippy_lint_api::{Batch, Descriptor, Input, Status};
use std::sync::atomic::{AtomicU32, Ordering};

static SCANS: AtomicU32 = AtomicU32::new(0);
#[stabby::export]
pub extern "C" fn whippy_lints_v1(index: u32) -> Descriptor {
    Descriptor {
        major: if index == 0 { 2 } else { 1 },
        minor: 0,
        required: match index {
            1 => 1 << 63,
            3 => 1,
            _ => 0,
        },
        rules: 4,
        rule: "broken::marker".into(),
        schema: 1,
    }
}

#[stabby::export]
#[allow(
    unsafe_code,
    reason = "Match the SDK input contract for the rejection control"
)]
pub unsafe extern "C" fn whippy_scan_v1(_input: Input) -> Batch {
    SCANS.fetch_add(1, Ordering::Relaxed);
    Batch {
        status: Status::Invalid,
        handle: 0,
        count: 0,
    }
}

// Deliberately incompatible return layout.
#[stabby::export]
pub extern "C" fn whippy_read_v1() -> u32 {
    SCANS.load(Ordering::Relaxed)
}
