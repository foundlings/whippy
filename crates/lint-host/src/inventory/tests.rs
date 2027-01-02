#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::fs;
use std::path::PathBuf;

use super::{collect, Error};

#[test]
fn collects_sorted_rust_files_once_across_overlapping_roots() {
    let directory = tempfile::tempdir().unwrap();
    fs::create_dir_all(directory.path().join("src/nested")).unwrap();
    fs::write(directory.path().join("src/lib.rs"), "pub mod nested;\n").unwrap();
    fs::write(
        directory.path().join("src/nested/part.rs"),
        "pub struct Part;\n",
    )
    .unwrap();
    fs::write(directory.path().join("src/readme.txt"), "ignore\n").unwrap();

    let entries = collect(
        directory.path(),
        &[PathBuf::from("src"), PathBuf::from("src/nested")],
        &[],
    )
    .unwrap();

    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.path.as_str())
            .collect::<Vec<_>>(),
        ["src/lib.rs", "src/nested/part.rs"]
    );
    assert_eq!(entries[0].source, "pub mod nested;\n");
}

#[test]
fn exclusions_apply_before_source_reads_and_remove_descendants() {
    let directory = tempfile::tempdir().unwrap();
    fs::create_dir_all(directory.path().join("src/generated")).unwrap();
    fs::write(directory.path().join("src/keep.rs"), "struct Keep;\n").unwrap();
    fs::write(
        directory.path().join("src/generated/out.rs"),
        "struct Out;\n",
    )
    .unwrap();

    let entries = collect(
        directory.path(),
        &[PathBuf::from("src")],
        &[PathBuf::from("src/generated")],
    )
    .unwrap();

    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.path.as_str())
            .collect::<Vec<_>>(),
        ["src/keep.rs"]
    );
}

#[test]
fn rejects_absolute_and_parent_traversing_roots_and_exclusions() {
    let directory = tempfile::tempdir().unwrap();

    assert!(matches!(
        collect(directory.path(), &[PathBuf::from("/tmp")], &[]),
        Err(Error::InvalidRelativePath { .. })
    ));
    assert!(matches!(
        collect(directory.path(), &[PathBuf::from("src/../outside")], &[]),
        Err(Error::InvalidRelativePath { .. })
    ));
    assert!(matches!(
        collect(directory.path(), &[], &[PathBuf::from("../outside")]),
        Err(Error::InvalidRelativePath { .. })
    ));
}

#[cfg(unix)]
#[test]
fn refuses_symlink_roots_and_skips_symlink_entries() {
    use std::os::unix::fs::symlink;

    let directory = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::create_dir_all(directory.path().join("src")).unwrap();
    fs::write(outside.path().join("secret.rs"), "struct Secret;\n").unwrap();
    symlink(outside.path(), directory.path().join("src/linked")).unwrap();
    symlink(outside.path(), directory.path().join("linked-root")).unwrap();
    fs::create_dir_all(directory.path().join("outer")).unwrap();
    symlink(outside.path(), directory.path().join("outer/linked")).unwrap();

    let entries = collect(directory.path(), &[PathBuf::from("src")], &[]).unwrap();
    assert!(entries.is_empty());
    assert!(matches!(
        collect(directory.path(), &[PathBuf::from("linked-root")], &[]),
        Err(Error::SymlinkRoot { .. })
    ));
    assert!(matches!(
        collect(directory.path(), &[PathBuf::from("outer/linked")], &[]),
        Err(Error::SymlinkRoot { .. })
    ));
}

#[test]
fn allows_dot_as_a_root() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(directory.path().join("main.rs"), "fn main() {}\n").unwrap();
    let entries = collect(directory.path(), &[PathBuf::from(".")], &[]).unwrap();
    assert_eq!(entries[0].path, "main.rs");
}

#[test]
fn bounded_reads_reject_invalid_and_over_limit_sources() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let source = directory.path().join("orphan.rs");
    let roots = [PathBuf::from(".")];
    fs::write(&source, [0xff])?;
    assert!(matches!(
        collect(directory.path(), &roots, &[]),
        Err(Error::InvalidUtf8 { .. })
    ));
    let file = fs::File::create(source)?;
    file.set_len(u64::try_from(super::MAX_SOURCE_BYTES)? + 1)?;
    assert!(matches!(
        collect(directory.path(), &roots, &[]),
        Err(Error::LimitExceeded { .. })
    ));
    Ok(())
}
