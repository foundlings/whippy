#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::fs;
use std::path::PathBuf;

use super::{read, Error};

#[test]
fn reads_declared_files_and_direct_memberships_in_sorted_order() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("src")).unwrap();
    fs::write(root.path().join("z.rs"), "z\n").unwrap();
    fs::write(root.path().join("a.rs"), "a\n").unwrap();
    fs::write(root.path().join("src/b.rs"), "b\n").unwrap();
    fs::write(root.path().join("src/a.rs"), "a\n").unwrap();

    let table = read(
        root.path(),
        &[PathBuf::from("z.rs"), PathBuf::from("a.rs")],
        &[PathBuf::from("src")],
    )
    .unwrap();

    assert_eq!(
        table.files.keys().map(String::as_str).collect::<Vec<_>>(),
        ["a.rs", "z.rs"]
    );
    assert_eq!(table.files.get("a.rs").map(String::as_str), Some("a\n"));
    assert_eq!(
        table.directories.get("src").map(Vec::as_slice),
        Some(["a.rs".to_owned(), "b.rs".to_owned()].as_slice())
    );
}

#[test]
fn rejects_bad_paths_missing_entries_and_duplicate_declarations() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("file.rs"), "ok").unwrap();

    for path in [
        PathBuf::new(),
        PathBuf::from("/file.rs"),
        PathBuf::from("../file.rs"),
    ] {
        assert!(matches!(
            read(root.path(), &[path], &[]),
            Err(Error::InvalidRelativePath { .. })
        ));
    }
    assert!(matches!(
        read(root.path(), &[PathBuf::from("missing.rs")], &[]),
        Err(Error::Io { .. })
    ));
    assert!(matches!(
        read(
            root.path(),
            &[PathBuf::from("file.rs"), PathBuf::from("file.rs")],
            &[]
        ),
        Err(Error::DuplicateDeclaration { .. })
    ));
}

#[cfg(unix)]
#[test]
fn refuses_symlinks_in_declared_paths_without_reading_targets() {
    use std::os::unix::fs::symlink;

    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("secret"), "hidden").unwrap();
    symlink(outside.path(), root.path().join("linked-dir")).unwrap();
    symlink(
        outside.path().join("secret"),
        root.path().join("linked-file"),
    )
    .unwrap();

    assert!(matches!(
        read(root.path(), &[], &[PathBuf::from("linked-dir")]),
        Err(Error::SymlinkPath { .. })
    ));
    assert!(matches!(
        read(root.path(), &[PathBuf::from("linked-file")], &[]),
        Err(Error::SymlinkPath { .. })
    ));
}

#[test]
fn rejects_non_utf8_and_oversized_files() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("bad.rs"), [0xff]).unwrap();
    assert!(matches!(
        read(root.path(), &[PathBuf::from("bad.rs")], &[]),
        Err(Error::InvalidUtf8 { .. })
    ));
    let file = fs::File::create(root.path().join("large.rs")).unwrap();
    file.set_len(u64::try_from(super::MAX_FILE_BYTES).unwrap() + 1)
        .unwrap();
    assert!(matches!(
        read(root.path(), &[PathBuf::from("large.rs")], &[]),
        Err(Error::LimitExceeded { .. })
    ));
}
