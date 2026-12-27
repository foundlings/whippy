use super::{LINT, ModulePathSource, check};
use std::path::Path;

#[test]
fn reports_conventional_modules_with_children_only() {
    assert!(
        check(
            Path::new("src/sample.rs"),
            ModulePathSource::Conventional,
            true,
        )
        .is_some()
    );
    assert!(
        check(
            Path::new("src/sample.rs"),
            ModulePathSource::Conventional,
            false,
        )
        .is_none()
    );
    assert!(
        check(
            Path::new("src/sample/mod.rs"),
            ModulePathSource::Conventional,
            true,
        )
        .is_none()
    );
    assert!(check(Path::new("src/sample.rs"), ModulePathSource::Root, true,).is_none());
    assert!(check(Path::new("src/sample.rs"), ModulePathSource::Override, true,).is_none());
    assert!(
        check(
            Path::new("tests/sample.rs"),
            ModulePathSource::Conventional,
            true,
        )
        .is_some()
    );
    assert_eq!(LINT.default, whippy_levels::Level::Allow);
}
