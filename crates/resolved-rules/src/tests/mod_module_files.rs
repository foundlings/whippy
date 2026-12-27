use super::{LINT, ModulePathSource, check};
use std::path::Path;

#[test]
fn reports_only_conventional_mod_files_outside_test_directories() {
    assert!(
        check(
            Path::new("src/sample/mod.rs"),
            ModulePathSource::Conventional
        )
        .is_some()
    );
    assert!(check(Path::new("mod.rs"), ModulePathSource::Root).is_none());
    assert!(check(Path::new("src/sample/mod.rs"), ModulePathSource::Override).is_none());
    assert!(check(Path::new("src/sample.rs"), ModulePathSource::Conventional).is_none());
    assert!(
        check(
            Path::new("tests/sample/mod.rs"),
            ModulePathSource::Conventional
        )
        .is_none()
    );
    assert!(
        check(
            Path::new("src/tests/sample/mod.rs"),
            ModulePathSource::Conventional
        )
        .is_some()
    );
    assert_eq!(LINT.default, whippy_levels::Level::Allow);
}
