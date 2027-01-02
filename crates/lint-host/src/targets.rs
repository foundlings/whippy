//! Resolve plugin locations only against the immutable inputs supplied to this scan.
use super::{Batch, Error, Fix, Status, MAX_FINDINGS, MAX_ROW_BYTES, MAX_TOTAL_OUTPUT_BYTES};

pub struct Snapshot<'a> {
    revision: u64,
    files: &'a [&'a str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Location {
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

impl Location {
    pub fn span(revision: u64, file: u32, start: u32, end: u32) -> Self {
        Self::Span {
            revision,
            file,
            start,
            end,
        }
    }

    pub fn whole(revision: u64, file: u32) -> Self {
        Self::Whole { revision, file }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TargetFinding {
    pub location: Location,
    pub related: Vec<Location>,
    pub message: String,
    pub edit: Option<(Fix, String)>,
}

impl<'a> Snapshot<'a> {
    pub fn new(revision: u64, files: &'a [&'a str]) -> Self {
        Self { revision, files }
    }

    fn validate(&self, location: Location) -> Result<(), Error> {
        let (revision, file) = match location {
            Location::Virtual => return Ok(()),
            Location::Whole { revision, file } | Location::Span { revision, file, .. } => {
                (revision, file)
            },
        };
        if revision != self.revision {
            return Err(Error::Output);
        }
        let index = usize::try_from(file).map_err(|_| Error::Output)?;
        let source = self.files.get(index).ok_or(Error::Output)?;
        if let Location::Span { start, end, .. } = location {
            let start = usize::try_from(start).map_err(|_| Error::Output)?;
            let end = usize::try_from(end).map_err(|_| Error::Output)?;
            source.get(start..end).ok_or(Error::Output)?;
        }
        Ok(())
    }
}

/// A successful scan owns one batch, even when its first read fails.
pub fn finish_targets(
    snapshot: &Snapshot<'_>,
    batch: Batch,
    mut read: impl FnMut(u64, u32) -> Result<TargetFinding, Error>,
    release: impl FnOnce(u64) -> Status,
) -> Result<Vec<TargetFinding>, Error> {
    if batch.status != Status::Ok {
        return Err(Error::ScanStatus(batch.status));
    }
    let result = (|| {
        if batch.count > MAX_FINDINGS {
            return Err(Error::Limit);
        }
        let mut rows = Vec::new();
        let mut edits = Vec::new();
        let mut total = 0usize;
        for index in 0..batch.count {
            let row = read(batch.handle, index)?;
            snapshot.validate(row.location)?;
            for &related in &row.related {
                if !matches!(related, Location::Span { .. }) {
                    return Err(Error::Output);
                }
                snapshot.validate(related)?;
            }
            let mut size = row
                .message
                .len()
                .checked_add(std::mem::size_of_val(row.related.as_slice()))
                .ok_or(Error::Limit)?;
            if let Some((fix, replacement)) = &row.edit {
                let Location::Span {
                    file, start, end, ..
                } = row.location
                else {
                    return Err(Error::Output);
                };
                if *fix == Fix::None {
                    return Err(Error::Output);
                }
                size = size.checked_add(replacement.len()).ok_or(Error::Limit)?;
                edits.push((file, start, end));
            }
            total = total.checked_add(size).ok_or(Error::Limit)?;
            if size > MAX_ROW_BYTES || total > MAX_TOTAL_OUTPUT_BYTES {
                return Err(Error::Limit);
            }
            rows.push(row);
        }
        edits.sort_unstable();
        for pair in edits.windows(2) {
            if let [(file, start, end), (other, next, _)] = pair {
                if file == other && (next < end || next == start) {
                    return Err(Error::Output);
                }
            }
        }
        Ok(rows)
    })();
    if release(batch.handle) != Status::Ok {
        return Err(Error::Output);
    }
    result
}

mod operations;
pub(super) use operations::Operations;
