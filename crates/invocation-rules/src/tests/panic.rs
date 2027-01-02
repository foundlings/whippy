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
        "std::panic_2021",
        &settings,
        Target::Normal
    ));
    assert!(!found(
        false,
        Origin::Local,
        "std::panic_2021",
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
        true,
        Origin::Builtin,
        "std::panic_2021",
        &settings,
        Target::Normal
    ));
    let mut runtime_const_fn = example(true);
    runtime_const_fn.in_runtime_const_fn = true;
    assert!(check(
        &runtime_const_fn,
        Origin::Builtin,
        "std::panic_2021",
        &settings,
        Target::Normal
    )
    .is_some());
    settings.allow_panic_in_tests = true;
    assert!(!found(
        false,
        Origin::Builtin,
        "std::panic_2021",
        &settings,
        Target::Test
    ));
}
