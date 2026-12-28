"""Compare standard file and I/O checks on original source."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import check, driver, edits, package

SHORT = (
    "nonsensical_open_options",
    "ineffective_open_options",
    "suspicious_open_options",
    "non_octal_unix_permissions",
    "permissions_set_readonly_false",
    "unused_io_amount",
    "seek_from_current",
    "seek_to_start_instead_of_rewind",
    "unbuffered_bytes",
)
NAMES = tuple(f"clippy::{name}" for name in SHORT)
IMPORTS = """use std::fs::{DirBuilder, File, OpenOptions, Permissions};
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
"""
SOURCE = """fn check<R: Read, B: BufRead, S: Seek, W: Write>(
    mut file: File, mut permissions: Permissions, raw: R, buffered: B,
    mut seekable: S, mut writer: W,
) -> io::Result<()> {
    let _ = OpenOptions::new().append(true).truncate(true).open("log");
    let _ = File::options().write(true).append(true).open("log");
    let _ = OpenOptions::new().create(true).write(true).open("log");
    let _ = OpenOptions::new().create(true).write(true).truncate(false).open("log");
    let _ = OpenOptions::new().append(true).write(false).open("log");
    let _ = OpenOptions::new().mode(612);
    let _ = DirBuilder::new().mode(754);
    let _ = Permissions::from_mode(0x184);
    permissions.set_mode((712));
    permissions.set_mode(0o712);
    permissions.set_mode(0b111_001_010);
    permissions.set_readonly(false);
    permissions.set_readonly(true);
    writer.write(b"marks")?;
    let _ = writer.write(b"marks")?;
    let amount = file.read(&mut [0]).unwrap();
    if amount == 0 { return Ok(()); }
    seekable.seek(SeekFrom::Current(0))?;
    seekable.seek(SeekFrom::Current(2))?;
    seekable.seek(SeekFrom::Start(0));
    let _position = seekable.seek(SeekFrom::Start(0))?;
    let _ = raw.bytes();
    let _ = buffered.bytes();
    Ok(())
}

trait ExtraOption {
    fn select_output(&mut self, flag: bool) -> &mut Self;
}
impl ExtraOption for OpenOptions {
    fn select_output(&mut self, flag: bool) -> &mut Self {
        self.truncate(flag)
    }
}
struct Custom;
impl Custom {
    fn new() -> Self { Self }
    fn create(self, _: bool) -> Self { self }
    fn append(self, _: bool) -> Self { self }
    fn truncate(self, _: bool) -> Self { self }
    fn write(self, _: bool) -> Self { self }
    fn open(self, _: &str) {}
    fn mode(&self, _: u32) {}
    fn set_readonly(&self, _: bool) {}
    fn seek(&self, _: SeekFrom) {}
    fn bytes(self) {}
}
fn custom() {
    let _ = OpenOptions::new().create(true).select_output(false).open("log");
    Custom::new().create(true).write(true).append(true).truncate(true).open("log");
    Custom.mode(612);
    Custom.set_readonly(false);
    Custom.seek(SeekFrom::Current(0));
    Custom.seek(SeekFrom::Start(0));
    Custom.bytes();
}
fn main() {}
"""
BOUNDARIES = """fn contexts<R: Read + Write>(mut reader: R) {
    reader.read(&mut [0]).ok();
    reader.write(b"entry").expect("entry");
    match reader.read(&mut [0]) {
        Ok(_) => (),
        Err(_) => (),
    };
    if let Ok(..) = reader.read(&mut [0]) {}
}
fn consume<R: Read + Write>(mut reader: R) {
    match reader.read(&mut [0]) {
        Ok(value) => { std::hint::black_box(value); }
        Err(_) => (),
    }
    match reader.read(&mut [0]) {
        Ok(_) => unreachable!(),
        Err(_) => (),
    }
}
struct LoggingReader;
impl Read for LoggingReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.read_vectored(&mut [io::IoSliceMut::new(buf)])?;
        Ok(0)
    }
}
fn flags(mut options: OpenOptions) {
    let _ = OpenOptions::new().read(true).truncate(true).write(false).open("items");
    let _ = OpenOptions::new().read(false).read(true).open("items");
    let _ = options.write({ true }).append(true).open("items");
    options.truncate(false);
    let _ = options.create(true).open("items");
}
#[clippy::msrv = "1.50"]
fn old_cursor<S: Seek>(s: &mut S) {
    let _ = s.seek(SeekFrom::Current(0));
    let _ = s.seek(SeekFrom::Start(0));
}
fn current_cursor<S: Seek>(s: &mut S) {
    use SeekFrom::Current as At;
    let _ = s.seek(At(0));
    s.seek(SeekFrom::Start(0));
    let _ = s.seek(SeekFrom::Start(0));
    let _ = s.seek(SeekFrom::Current(0i64));
}
fn main() {}
"""
REPLACEMENTS = (
    (".append(true).truncate(true)", ".append(true).truncate(false)"),
    ("File::options().write(true).append(true)", "File::options().append(true)"),
    ('.create(true).write(true).open("log")', '.create(false).write(true).open("log")'),
    (".mode(612)", ".mode(0o612)"),
    (".mode(754)", ".mode(0o754)"),
    ("from_mode(0x184)", "from_mode(0o604)"),
    ("set_mode((712))", "set_mode(0o712)"),
    ("permissions.set_readonly(false)", "permissions.set_readonly(true)"),
    ('writer.write(b"marks")?;', 'writer.write_all(b"marks")?;'),
    ("seekable.seek(SeekFrom::Current(0))?", "seekable.stream_position()?"),
    ("seekable.seek(SeekFrom::Start(0));", "seekable.rewind();"),
    ("raw.bytes()", "io::BufReader::new(raw).bytes()"),
)


def compare(directory, root, text, expected_counts):
    reference = driver(directory, text, NAMES)
    counts = Counter()
    for (site, _message), count in reference.items():
        counts[site.lint] += count
    assert counts == expected_counts, counts
    return check(root, text, NAMES, reference)


def main():
    with TemporaryDirectory() as temporary:
        directory = Path(temporary)
        root = package(directory)
        original = IMPORTS + SOURCE
        changed = original
        for old, new in REPLACEMENTS:
            assert old in changed, old
            changed = changed.replace(old, new)
        counts = Counter(dict(zip(NAMES, (1, 1, 1, 4, 1, 1, 1, 1, 1), strict=True)))
        suppressed = "#![allow(" + ", ".join(NAMES) + ")]\n"
        escalated = "#![deny(" + ", ".join(NAMES) + ")]\n"
        before = compare(directory, root, original, counts)
        after = compare(directory, root, changed, Counter())
        compare(directory, root, suppressed + original, Counter())
        compare(directory, root, escalated + original, counts)
        boundary_counts = Counter(dict(zip(NAMES, (2, 1, 0, 0, 0, 4, 1, 1, 0), strict=True)))
        boundary_counts = +boundary_counts
        compare(directory, root, IMPORTS + BOUNDARIES, boundary_counts)
        edits(root, (original, before), (changed, after))
        print("Nine file and I/O rules match Clippy on original controls, levels and a served edit reversal.")


if __name__ == "__main__":
    main()
