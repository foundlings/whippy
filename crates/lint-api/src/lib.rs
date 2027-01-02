//! V1 wire types. All borrowed inputs expire on return. Plugin allocations
//! stay behind a batch handle until release on the scanning thread.
use stabby::str::Str;
pub mod semantic;
pub mod syntax;
pub mod targets;
use syntax::SyntaxAccess;
use std::{
    cell::RefCell,
    sync::atomic::{AtomicU64, Ordering},
};

#[stabby::stabby]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Status {
    Ok,
    Unsupported,
    Expired,
    Invalid,
    Busy,
    Panicked,
    Limit,
}

#[stabby::stabby]
pub struct Descriptor {
    pub rule: Str<'static>,
    pub required: u64,
    pub rules: u32,
    pub schema: u32,
    pub major: u16,
    pub minor: u16,
}

/// Per-rule metadata negotiated independently from the scan ABI.
#[stabby::stabby]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Scope {
    File,
    Crate,
    Manifest,
    Workspace,
}

/// Whether a lint can participate in a baseline.
#[stabby::stabby]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Baseline {
    Eligible,
    Protected,
}

/// Separately checked per-rule contract metadata. `inputs` and `groups` are
/// comma-separated selectors whose storage remains owned by the library.
#[stabby::stabby]
pub struct Contract {
    pub id: Str<'static>,
    pub scope: Scope,
    pub baseline: Baseline,
    pub schema: u32,
    pub required: u64,
    pub inputs: Str<'static>,
    pub groups: Str<'static>,
}

// Stabby cannot reflect a higher-ranked function pointer. Only this wire
// representation erases lifetimes. Plugin code receives a scoped Request.
#[stabby::stabby]
pub struct Text {
    ptr: *const u8,
    len: usize,
}

impl Text {
    fn new(text: &str) -> Self {
        Self {
            ptr: text.as_ptr(),
            len: text.len(),
        }
    }

    #[expect(
        unsafe_code,
        reason = "Reborrow the host input only for the synchronous callback"
    )]
    unsafe fn view(&self) -> Result<Str<'_>, Status> {
        // SAFETY: The scan contract requires live readable buffers until return.
        std::str::from_utf8(unsafe { std::slice::from_raw_parts(self.ptr, self.len) })
            .map(Str::new)
            .map_err(|_cause| Status::Invalid)
    }
}

#[stabby::stabby]
pub struct Input {
    path: Text,
    source: Text,
    options: Text,
    facts: Text,
    rule: u32,
}

impl Input {
    #[must_use]
    pub fn new(rule: u32, path: &str, source: &str, options: &str, facts: &str) -> Self {
        Self {
            rule,
            path: Text::new(path),
            source: Text::new(source),
            options: Text::new(options),
            facts: Text::new(facts),
        }
    }
    /// # Safety
    /// All input strings must remain live and unchanged through the call.
    #[expect(
        unsafe_code,
        reason = "Reconstitute scoped views at the native boundary"
    )]
    pub unsafe fn scan(
        &self,
        scan: for<'a> fn(Request<'a>) -> Result<Vec<Finding>, Status>,
    ) -> Batch {
        run(|| {
            // SAFETY: The caller keeps all four buffers alive.
            let request = unsafe {
                Request {
                    rule: self.rule,
                    path: self.path.view()?,
                    source: self.source.view()?,
                    options: self.options.view()?,
                    facts: self.facts.view()?,
                }
            };
            scan(request)
        })
    }

    /// Invoke a syntax-aware rule while all borrowed host buffers remain live.
    ///
    /// # Safety
    /// All input strings and syntax-query state must remain live through return.
    #[expect(
        unsafe_code,
        reason = "Reconstitute scoped views at the native boundary"
    )]
    pub unsafe fn scan_syntax(
        &self,
        syntax: SyntaxAccess,
        scan: for<'a> fn(Request<'a>, SyntaxAccess) -> Result<Vec<Finding>, Status>,
    ) -> Batch {
        run(|| {
            // SAFETY: The caller keeps all four buffers and query state alive.
            let request = unsafe {
                Request {
                    rule: self.rule,
                    path: self.path.view()?,
                    source: self.source.view()?,
                    options: self.options.view()?,
                    facts: self.facts.view()?,
                }
            };
            scan(request, syntax)
        })
    }
}

#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub path: Str<'a>,
    pub source: Str<'a>,
    pub options: Str<'a>,
    pub facts: Str<'a>,
    pub rule: u32,
}

#[stabby::stabby]
#[derive(Clone, Copy)]
pub struct Batch {
    pub handle: u64,
    pub count: u32,
    pub status: Status,
}

#[stabby::stabby]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Fix {
    None,
    MachineApplicable,
    MaybeIncorrect,
}

#[stabby::stabby]
pub struct Row {
    pub start: u32,
    pub end: u32,
    pub message_len: u32,
    pub replacement_len: u32,
    pub status: Status,
    pub fix: Fix,
}

/// Plugin-local. The SDK copies UTF-8 into a host-owned buffer.
pub struct Finding {
    pub start: u32,
    pub end: u32,
    pub message: String,
    pub replacement: String,
    pub fix: Fix,
}

struct Rows {
    text: Vec<Finding>,
    targets: Option<Vec<targets::Locations>>,
}

static NEXT: AtomicU64 = AtomicU64::new(1);
thread_local! {
    static ACTIVE: RefCell<Option<(u64, Rows)>> = const { RefCell::new(None) };
}

pub fn run(scan: impl FnOnce() -> Result<Vec<Finding>, Status>) -> Batch {
    run_rows(|| {
        Ok(Rows {
            text: scan()?,
            targets: None,
        })
    })
}

fn run_rows(scan: impl FnOnce() -> Result<Rows, Status>) -> Batch {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ACTIVE.with(|slot| {
            let mut slot = slot.try_borrow_mut().map_err(|_cause| Status::Busy)?;
            if slot.is_some() {
                return Err(Status::Busy);
            }
            let rows = scan()?;
            let count = u32::try_from(rows.text.len()).map_err(|_cause| Status::Limit)?;
            let handle = NEXT
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                .map_err(|_cause| Status::Limit)?;
            *slot = Some((handle, rows));
            Ok(Batch {
                status: Status::Ok,
                handle,
                count,
            })
        })
    }));
    let status = match outcome {
        Ok(Ok(batch)) => return batch,
        Ok(Err(Status::Ok)) => Status::Invalid,
        Ok(Err(status)) => status,
        Err(_) => Status::Panicked,
    };
    Batch {
        status,
        handle: 0,
        count: 0,
    }
}

#[doc(hidden)]
pub fn unsupported_scan(_request: Request<'_>) -> Result<Vec<Finding>, Status> {
    Err(Status::Unsupported)
}

#[must_use]
pub fn release(handle: u64) -> Status {
    ACTIVE.with(|slot| {
        let Ok(mut slot) = slot.try_borrow_mut() else {
            return Status::Busy;
        };
        if slot.as_ref().is_some_and(|(id, _)| *id == handle) {
            *slot = None;
            Status::Ok
        } else {
            Status::Expired
        }
    })
}

pub fn read(handle: u64, index: u32, output: &mut [u8]) -> Row {
    let result = ACTIVE.with(|slot| {
        let slot = slot.try_borrow().map_err(|_cause| Status::Busy)?;
        let (_, rows) = slot
            .as_ref()
            .filter(|(id, _)| *id == handle)
            .ok_or(Status::Expired)?;
        let row = rows
            .text
            .get(usize::try_from(index).map_err(|_cause| Status::Invalid)?)
            .ok_or(Status::Invalid)?;
        let message_len = u32::try_from(row.message.len()).map_err(|_cause| Status::Limit)?;
        let replacement_len =
            u32::try_from(row.replacement.len()).map_err(|_cause| Status::Limit)?;
        let buffers = output
            .split_at_mut_checked(row.message.len())
            .and_then(|(message, rest)| {
                rest.get_mut(..row.replacement.len())
                    .map(|replacement| (message, replacement))
            });
        let status = if let Some((message, replacement)) = buffers {
            message.copy_from_slice(row.message.as_bytes());
            replacement.copy_from_slice(row.replacement.as_bytes());
            Status::Ok
        } else {
            Status::Limit
        };
        Ok(Row {
            status,
            start: row.start,
            end: row.end,
            fix: row.fix,
            message_len,
            replacement_len,
        })
    });
    match result {
        Ok(row) => row,
        Err(status) => Row {
            status,
            start: 0,
            end: 0,
            message_len: 0,
            replacement_len: 0,
            fix: Fix::None,
        },
    }
}

/// Reconstitute the host output slice at the native ABI boundary.
///
/// # Safety
/// A non-null pointer must be valid for exclusive access to `len` bytes.
#[expect(
    unsafe_code,
    reason = "Validate pointer-length pairs at the native boundary"
)]
pub unsafe fn read_pointer(handle: u64, index: u32, output: *mut u8, len: usize) -> Row {
    if output.is_null() {
        if len != 0 {
            return Row {
                status: Status::Invalid,
                start: 0,
                end: 0,
                message_len: 0,
                replacement_len: 0,
                fix: Fix::None,
            };
        }
        return read(handle, index, &mut []);
    }
    // SAFETY: The caller guarantees valid exclusive storage for non-null pointers.
    read(handle, index, unsafe {
        std::slice::from_raw_parts_mut(output, len)
    })
}

#[macro_export]
macro_rules! export_lints {
    ($descriptor:path, $scan:path) => {
        #[stabby::export]
        pub extern "C" fn whippy_lints_v1(index: u32) -> $crate::Descriptor {
            $descriptor(index)
        }
        #[stabby::export]
        pub unsafe extern "C" fn whippy_scan_v1(input: $crate::Input) -> $crate::Batch {
            unsafe { input.scan($scan) }
        }
        #[stabby::export]
        pub unsafe extern "C" fn whippy_read_v1(
            handle: u64,
            index: u32,
            output: *mut u8,
            len: usize,
        ) -> $crate::Row {
            unsafe { $crate::read_pointer(handle, index, output, len) }
        }
        #[stabby::export]
        pub extern "C" fn whippy_release_v1(handle: u64) -> $crate::Status {
            $crate::release(handle)
        }
    };
}

/// Export separately checked metadata for each descriptor in a lint pack.
#[macro_export]
macro_rules! export_contract {
    ($contract:path) => {
        #[stabby::export]
        pub extern "C" fn whippy_contract_v1(index: u32) -> $crate::Contract {
            $contract(index)
        }
    };
}

/// Export the stable v1 surface plus the borrowed syntax query operation.
#[macro_export]
macro_rules! export_syntax_lints {
    ($descriptor:path, $scan:path) => {
        $crate::export_lints!($descriptor, $crate::unsupported_scan);
        #[stabby::export]
        pub unsafe extern "C" fn whippy_scan_syntax_v1(
            input: $crate::Input,
            syntax: $crate::syntax::SyntaxAccess,
        ) -> $crate::Batch {
            unsafe { input.scan_syntax(syntax, $scan) }
        }
    };
}

#[cfg(test)]
mod target_tests;
