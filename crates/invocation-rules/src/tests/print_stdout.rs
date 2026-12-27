use super::check;
use crate::{Target, example};
use whippy_clippy_config::settings::Settings;
use whippy_evidence::Origin;

#[test]
fn only_the_standard_macro_outside_exempt_contexts() {
    let found = |constant, origin, path: &str, settings: &Settings, target| {
        check(&example(constant), origin, path, settings, target).is_some()
    };
    let mut settings = Settings::default();
    assert!(found(
        false,
        Origin::Builtin,
        "std::println",
        &settings,
        Target::Normal
    ));
    assert!(!found(
        false,
        Origin::Local,
        "std::println",
        &settings,
        Target::Normal
    ));
    assert!(!found(
        false,
        Origin::Builtin,
        "std::format",
        &settings,
        Target::Normal
    ));
    assert!(!found(
        false,
        Origin::Builtin,
        "std::println",
        &settings,
        Target::BuildScript
    ));
    settings.allow_print_in_tests = true;
    assert!(!found(
        false,
        Origin::Builtin,
        "std::println",
        &settings,
        Target::Test
    ));
}
