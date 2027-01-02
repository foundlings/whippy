//! Only opens explicitly supplied, trusted synthetic fixtures.
mod contracts;
use stabby::{libloading::StabbyLibrary};
use libloading::Library;
use whippy_lint_api::{Batch, Descriptor, Fix, Input, Row, Status};
use std::error::Error;

type Failure = Box<dyn Error + Send + Sync>;
type Entry = extern "C" fn(u32) -> Descriptor;
type Release = extern "C" fn(u64) -> Status;
const MINOR: u16 = if cfg!(feature = "extension") { 1 } else { 0 };

#[derive(Debug, PartialEq)]
enum Rejection {
    Major,
    Capability,
    Layout,
}

#[expect(
    unsafe_code,
    reason = "Stabby checks each signature before any fixture callback"
)]
fn admit(lib: &Library, index: u32) -> Result<Descriptor, Rejection> {
    // SAFETY: The caller holds the trusted library for the descriptor lifetime.
    let entry = unsafe { lib.get_stabbied::<Entry>(b"whippy_lints_v1") }
        .map_err(|_cause| Rejection::Layout)?;
    let descriptor = entry(index);
    if descriptor.major != 1 {
        return Err(Rejection::Major);
    }
    if descriptor.required & !u64::from(MINOR) != 0 {
        return Err(Rejection::Capability);
    }
    // SAFETY: Only the checked report is accessed during admission.
    unsafe {
        lib.get_stabbied::<unsafe extern "C" fn(u64, u32, *mut u8, usize) -> Row>(b"whippy_read_v1")
    }
    .map_err(|_cause| Rejection::Layout)?;
    Ok(descriptor)
}

#[expect(
    unsafe_code,
    reason = "Load only the two locally built conformance libraries"
)]
fn main() -> Result<(), Failure> {
    let mut args = std::env::args_os().skip(1).peekable();
    let empty_buffer_mode = args.peek().is_some_and(|arg| arg == "--empty-buffer");
    if empty_buffer_mode {
        args.next();
        if !cfg!(feature = "extension") {
            return Err("empty buffer mode requires the additive host".into());
        }
    }
    if args.peek().is_some_and(|arg| arg == "--contracts") {
        args.next();
        let pack = args.next().ok_or("missing pack")?;
        let directory = args.next().ok_or("missing manifests")?;
        return contracts::check(
            std::path::Path::new(&pack),
            std::path::Path::new(&directory),
        );
    }
    // SAFETY: These two fixtures are built by the conformance script from reviewed code.
    let (good, bad) = unsafe {
        (
            Library::new(args.next().ok_or("missing fixture")?)?,
            Library::new(args.next().ok_or("missing rejection fixture")?)?,
        )
    };
    let descriptor = admit(&good, 0).map_err(|_cause| "valid fixture rejected")?;
    // SAFETY: The checked symbols remain bound to the live libraries in this function.
    let (scan, read, release, counter) = unsafe {
        (
            good.get_stabbied::<unsafe extern "C" fn(Input) -> Batch>(b"whippy_scan_v1")?,
            good.get_stabbied::<unsafe extern "C" fn(u64, u32, *mut u8, usize) -> Row>(
                b"whippy_read_v1",
            )?,
            good.get_stabbied::<Release>(b"whippy_release_v1")?,
            bad.get_stabbied::<extern "C" fn() -> u32>(b"whippy_read_v1")?,
        )
    };
    // SAFETY: Inputs and output slices remain borrowed through each synchronous call.
    let invoke =
        |options: &str| unsafe { scan(Input::new(0, "src/lib.rs", "é TODO", options, "")) };
    let copy = |handle, buf: &mut [u8]| unsafe { read(handle, 0, buf.as_mut_ptr(), buf.len()) };
    let batch = invoke("");
    assert_eq!(batch.status, Status::Ok);
    assert_eq!(batch.count, 1);
    if empty_buffer_mode {
        let sdk_null_nonempty =
            unsafe { whippy_lint_api::read_pointer(batch.handle, 0, std::ptr::null_mut(), 1) };
        assert_eq!(sdk_null_nonempty.status, Status::Invalid);
        let null_empty = unsafe { read(batch.handle, 0, std::ptr::null_mut(), 0) };
        let mut empty = [];
        let nonnull_empty = unsafe { read(batch.handle, 0, empty.as_mut_ptr(), empty.len()) };
        let null_nonempty = unsafe { read(batch.handle, 0, std::ptr::null_mut(), 1) };
        assert_eq!(null_empty.status, Status::Limit);
        assert_eq!(null_empty.status, nonnull_empty.status);
        assert_eq!(null_empty.message_len, nonnull_empty.message_len);
        assert_eq!(null_empty.replacement_len, nonnull_empty.replacement_len);
        assert_eq!(null_empty.message_len, 12);
        assert_eq!(null_empty.replacement_len, 4);
        assert_eq!(null_nonempty.status, Status::Invalid);
    }
    assert_eq!(invoke("").status, Status::Busy);
    let mut bytes = [0; 128];
    let row = copy(batch.handle, &mut bytes);
    assert_eq!(row.status, Status::Ok);
    assert_eq!(row.fix, Fix::MachineApplicable);
    let (message, rest) = bytes
        .split_at_checked(usize::try_from(row.message_len)?)
        .ok_or("bad message")?;
    let replacement = rest
        .get(..usize::try_from(row.replacement_len)?)
        .ok_or("bad replacement")?;
    assert_eq!(release(batch.handle), Status::Ok);
    assert_eq!(release(batch.handle), Status::Expired);
    assert_eq!(copy(batch.handle, &mut [0; 128]).status, Status::Expired);
    assert_eq!(invoke("exercise-panic").status, Status::Panicked);
    let next = invoke("");
    assert_eq!(next.status, Status::Ok);
    assert_ne!(next.handle, batch.handle);
    assert_eq!(release(next.handle), Status::Ok);
    assert_eq!(admit(&bad, 0).err(), Some(Rejection::Major));
    assert_eq!(admit(&bad, 1).err(), Some(Rejection::Capability));
    assert_eq!(admit(&bad, 2).err(), Some(Rejection::Layout));
    // Only the additive host accepts capability bit zero and reaches layout validation.
    assert_eq!(
        admit(&bad, 3).err(),
        Some(if cfg!(feature = "extension") {
            Rejection::Layout
        } else {
            Rejection::Capability
        })
    );
    assert_eq!(counter(), 0);
    use std::io::Write;
    writeln!(
        std::io::stdout(),
        "v1.{MINOR} {} {}..{} {} with {}",
        descriptor.rule,
        row.start,
        row.end,
        std::str::from_utf8(message)?,
        std::str::from_utf8(replacement)?
    )?;
    writeln!(
        std::io::stdout(),
        "major layout capability rejected before scan\nreleased expired panic contained"
    )?;
    if empty_buffer_mode {
        writeln!(std::io::stdout(), "empty buffer rejected safely")?;
    }
    Ok(())
}
