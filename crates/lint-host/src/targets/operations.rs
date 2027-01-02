use super::{finish_targets, Location, Snapshot, TargetFinding};
use crate::{decode_text, Error, Rule, MAX_INPUT_BYTES, MAX_ROW_BYTES};
use libloading::Library;
use stabby::libloading::StabbyLibrary;
use std::sync::atomic::{AtomicU64, Ordering};
use whippy_lint_api::{
    targets::{Kind, LocationRow},
    Batch, Fix, Input, Status,
};

type Scan = unsafe extern "C" fn(Input, u64) -> Batch;
type Read = extern "C" fn(u64, u32, u32) -> LocationRow;
static NEXT: AtomicU64 = AtomicU64::new(1);

pub(crate) struct Operations {
    scan: Scan,
    read: Read,
}

impl Operations {
    #[expect(
        unsafe_code,
        reason = "Resolve both checked symbols from the pinned library"
    )]
    pub(crate) fn load(library: &Library) -> Result<Self, Error> {
        // SAFETY: Stabby checks both signatures. Rule retains the library.
        unsafe {
            Ok(Self {
                scan: *library
                    .get_stabbied::<Scan>(b"whippy_scan_targets_v1")
                    .map_err(|_| Error::Abi)?,
                read: *library
                    .get_stabbied::<Read>(b"whippy_read_target_v1")
                    .map_err(|_| Error::Abi)?,
            })
        }
    }
}

fn location(row: &LocationRow) -> Result<Location, Error> {
    if row.status != Status::Ok {
        return Err(Error::Output);
    }
    match row.kind {
        Kind::Span => Ok(Location::span(row.revision, row.file, row.start, row.end)),
        Kind::Whole if row.start == 0 && row.end == 0 => {
            Ok(Location::whole(row.revision, row.file))
        },
        Kind::Virtual if (row.revision, row.file, row.start, row.end) == (0, 0, 0, 0) => {
            Ok(Location::Virtual)
        },
        _ => Err(Error::Output),
    }
}

impl Rule {
    #[expect(
        unsafe_code,
        reason = "Call checked scan and text operations with live host buffers"
    )]
    pub fn scan_targets(&self, files: &[&str], facts: &str) -> Result<Vec<TargetFinding>, Error> {
        let ops = self.targets.as_ref().ok_or(Error::InconsistentContract)?;
        if facts.len() > MAX_INPUT_BYTES || self.options.len() > MAX_INPUT_BYTES {
            return Err(Error::Limit);
        }
        let revision = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| Error::Limit)?;
        let snapshot = Snapshot::new(revision, files);
        let mut bytes = vec![0; MAX_ROW_BYTES];
        let mut total = 0;
        let input = Input::new(self.index, "", "", &self.options, facts);
        // SAFETY: All input strings remain borrowed until this call returns.
        let batch = unsafe { (ops.scan)(input, revision) };
        finish_targets(
            &snapshot,
            batch,
            |handle, index| {
                let primary = (ops.read)(handle, index, 0);
                let target = location(&primary)?;
                if primary.related > crate::MAX_FINDINGS {
                    return Err(Error::Limit);
                }
                let mut related = Vec::new();
                for n in 1..=primary.related {
                    let row = (ops.read)(handle, index, n);
                    if row.related != primary.related {
                        return Err(Error::Output);
                    }
                    related.push(location(&row)?);
                }
                // SAFETY: The plugin receives exclusive use of this buffer for this call.
                let raw =
                    unsafe { (self.library.read)(handle, index, bytes.as_mut_ptr(), bytes.len()) };
                if raw.status != Status::Ok || (raw.start, raw.end) != (primary.start, primary.end)
                {
                    return Err(Error::Output);
                }
                let text = decode_text(raw, &bytes, &mut total)?;
                Ok(TargetFinding {
                    location: target,
                    related,
                    message: text.message,
                    edit: (text.fix != Fix::None).then_some((text.fix, text.replacement)),
                })
            },
            |handle| (self.library.release)(handle),
        )
    }
}
