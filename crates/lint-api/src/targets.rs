//! Optional location metadata sharing the checked text batch and release operation.
use super::{Batch, Finding, Fix, Rows, Status, ACTIVE};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    Virtual,
    Whole {
        revision: u64,
        file: u32,
    },
    Span {
        revision: u64,
        file: u32,
        start: u32,
        end: u32,
    },
}

pub struct Targeted {
    pub primary: Target,
    pub related: Vec<Target>,
    pub message: String,
    pub edit: Option<(Fix, String)>,
}

pub(super) struct Locations {
    primary: Target,
    related: Vec<Target>,
}

#[stabby::stabby]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Kind {
    Span,
    Whole,
    Virtual,
}

#[stabby::stabby]
pub struct LocationRow {
    pub status: Status,
    pub kind: Kind,
    pub revision: u64,
    pub file: u32,
    pub start: u32,
    pub end: u32,
    pub related: u32,
}

pub fn run(scan: impl FnOnce() -> Result<Vec<Targeted>, Status>) -> Batch {
    super::run_rows(|| {
        let rows = scan()?;
        let mut text = Vec::with_capacity(rows.len());
        let mut targets = Vec::with_capacity(rows.len());
        for row in rows {
            let (start, end) = match row.primary {
                Target::Span { start, end, .. } => (start, end),
                Target::Whole { .. } | Target::Virtual => (0, 0),
            };
            let (fix, replacement) = match row.edit {
                Some((Fix::None, _)) => return Err(Status::Invalid),
                Some(edit) => edit,
                None => (Fix::None, String::new()),
            };
            text.push(Finding {
                start,
                end,
                message: row.message,
                replacement,
                fix,
            });
            targets.push(Locations {
                primary: row.primary,
                related: row.related,
            });
        }
        Ok(Rows {
            text,
            targets: Some(targets),
        })
    })
}

/// Index zero is the primary location. Subsequent indexes select related spans.
pub fn read(handle: u64, index: u32, location: u32) -> LocationRow {
    let result = ACTIVE.with(|slot| {
        let slot = slot.try_borrow().map_err(|_| Status::Busy)?;
        let (_, rows) = slot
            .as_ref()
            .filter(|(id, _)| *id == handle)
            .ok_or(Status::Expired)?;
        let targets = rows.targets.as_ref().ok_or(Status::Unsupported)?;
        let row = targets
            .get(usize::try_from(index).map_err(|_| Status::Invalid)?)
            .ok_or(Status::Invalid)?;
        let target = match location.checked_sub(1) {
            None => row.primary,
            Some(n) => *row
                .related
                .get(usize::try_from(n).map_err(|_| Status::Invalid)?)
                .ok_or(Status::Invalid)?,
        };
        Ok((
            target,
            u32::try_from(row.related.len()).map_err(|_| Status::Limit)?,
        ))
    });
    let (status, target, related) = match result {
        Ok((target, count)) => (Status::Ok, target, count),
        Err(error) => (error, Target::Virtual, 0),
    };
    let (kind, revision, file, start, end) = match target {
        Target::Virtual => (Kind::Virtual, 0, 0, 0, 0),
        Target::Whole { revision, file } => (Kind::Whole, revision, file, 0, 0),
        Target::Span {
            revision,
            file,
            start,
            end,
        } => (Kind::Span, revision, file, start, end),
    };
    LocationRow {
        status,
        kind,
        revision,
        file,
        start,
        end,
        related,
    }
}

/// # Safety
/// The input buffers must remain readable for the duration of the scan.
#[expect(
    unsafe_code,
    reason = "Borrow only the host buffers supplied to this checked call"
)]
pub unsafe fn scan(
    input: super::Input,
    revision: u64,
    rule: for<'a> fn(super::Request<'a>, u64) -> Result<Vec<Targeted>, Status>,
) -> Batch {
    run(|| {
        // SAFETY: Callers keep the four immutable buffers live through the callback.
        let request = unsafe {
            super::Request {
                rule: input.rule,
                path: input.path.view()?,
                source: input.source.view()?,
                options: input.options.view()?,
                facts: input.facts.view()?,
            }
        };
        rule(request, revision)
    })
}

#[macro_export]
macro_rules! export_target_lints {
    ($scan:path) => {
        #[stabby::export]
        pub unsafe extern "C" fn whippy_scan_targets_v1(
            input: $crate::Input,
            revision: u64,
        ) -> $crate::Batch {
            // SAFETY: The host retains input storage until the scan returns.
            unsafe { $crate::targets::scan(input, revision, $scan) }
        }

        #[stabby::export]
        pub extern "C" fn whippy_read_target_v1(
            handle: u64,
            row: u32,
            location: u32,
        ) -> $crate::targets::LocationRow {
            $crate::targets::read(handle, row, location)
        }
    };
}
