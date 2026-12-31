"""Compare the original async I/O amount UI case with both pinned libraries."""
from collections import Counter
import os
from pathlib import Path
from tempfile import TemporaryDirectory

from rule_controls import BINARY, check, driver, edits, package
from nagz_differential import Finding

NAME = "clippy::unused_io_amount"
NAMES = (NAME,)
SOURCE_PATH = Path("corpus/clippy/ui/unused_io_amount.rs")
EXTRA_CONTROLS = """
struct LocalIo;
impl LocalIo {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> { Ok(1) }
}
fn custom_same_name_is_not_io() {
    let mut writer = LocalIo;
    let _ = writer.write(b"quiet");
}
#[expect(clippy::unused_io_amount)]
async fn expected_async_write<W: AsyncWrite + Unpin>(w: &mut W) {
    w.write(b"quiet").await.unwrap();
}
"""
ASYNC_SITES = {
    (89, 5), (95, 5), (103, 5), (110, 9), (119, 9), (128, 5), (134, 5),
}
REPLACEMENTS = (
    ("w.write(b\"hello world\").await.unwrap();", "w.write_all(b\"hello world\").await.unwrap();"),
    ("r.read(&mut buf[..]).await.unwrap();", "r.read_exact(&mut buf[..]).await.unwrap();"),
    ("w.write(b\"hello world\");", "w.write_all(b\"hello world\");"),
    ("w.write(b\"hello world\").await?;", "w.write_all(b\"hello world\").await?;"),
    ("r.read(&mut buf[..]).await.or(Err(Error::Kind))?;",
     "r.read_exact(&mut buf[..]).await.or(Err(Error::Kind))?;"),
    ("r.read(&mut buf[..]).await.unwrap();", "r.read_exact(&mut buf[..]).await.unwrap();"),
)


def artifacts():
    directory = Path(os.environ["WHIPPY_ASYNC_IO_RLIB_DIR"]).resolve()
    futures = sorted(directory.glob("libfutures-*.rlib"))
    tokio = sorted(directory.glob("libtokio-*.rlib"))
    if len(futures) != 1 or len(tokio) != 1:
        raise ValueError("expected one staged futures and tokio rlib")
    return directory, (f"futures={futures[0]}", f"tokio={tokio[0]}")


def expected_level(reference, level):
    return Counter({
        (Finding(site.lint, site.path, site.line, site.column, level), message): count
        for (site, message), count in reference.items()
    })


def checked(root, text, reference, profile):
    levels = {site.level for site, _message in reference}
    if len(levels) > 1:
        raise ValueError(("mixed driver levels", levels))
    source = expected_level(reference, next(iter(levels), "warning"))
    return check(root, text, NAMES, source, clippy=profile == "clippy", nagz=profile == "nagz")


def main():
    directory, externs = artifacts()
    original = SOURCE_PATH.read_text() + EXTRA_CONTROLS
    changed = original
    for old, new in REPLACEMENTS:
        if old not in changed:
            raise ValueError(f"missing original UI control: {old}")
        changed = changed.replace(old, new)
    with TemporaryDirectory() as temporary:
        scratch = Path(temporary)
        reference = driver(scratch, original, NAMES, externs=externs,
                           options=("-L", f"dependency={directory}"))
        observed_sites = Counter({(site.line, site.column): count
                                  for (site, _message), count in reference.items()})
        if any(observed_sites[site] != 1 for site in ASYNC_SITES):
            raise ValueError(("pinned async sites", observed_sites))
        after_reference = driver(scratch, changed, NAMES, externs=externs,
                                 options=("-L", f"dependency={directory}"))
        if any((site.line, site.column) in ASYNC_SITES for site, _ in after_reference):
            raise ValueError(("served async edit retained a finding", after_reference))

        root = package(scratch)
        manifest = root / "Cargo.toml"
        manifest.write_text(manifest.read_text().replace('name="control"',
                                                          'name="whippy-ui-scan"') +
                            '\n[dependencies]\nfutures = "=0.3.34"\n'
                            'tokio = { version = "=1.55.1", features = ["io-util"] }\n')
        lock_source = Path(__file__).resolve().parent.parent / "corpus/control/async-io-Cargo.lock"
        (root / "Cargo.lock").write_bytes(lock_source.read_bytes())
        states = ((original, reference), (changed, after_reference))
        checked(root, original, reference, None)
        checked(root, changed, after_reference, None)
        edits(root, *states)
        for profile in ("clippy", "nagz"):
            checked(root, original, reference, profile)
            checked(root, changed, after_reference, profile)
            edits(root, *states, clippy=profile == "clippy", nagz=profile == "nagz")

        denied = original.replace("#![warn(clippy::unused_io_amount)]",
                                  "#![deny(clippy::unused_io_amount)]", 1)
        deny_reference = driver(scratch, denied, NAMES, externs=externs,
                                options=("-L", f"dependency={directory}"))
        for profile in (None, "clippy", "nagz"):
            checked(root, denied, deny_reference, profile)
    if not BINARY.is_file():
        raise ValueError("Whippy release binary is unavailable")
    print("Async UI controls match pinned driver and Whippy in both profiles.")


if __name__ == "__main__":
    main()
