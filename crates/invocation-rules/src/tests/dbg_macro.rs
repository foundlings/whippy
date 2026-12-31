use super::check;
use crate::{Target, example};
use whippy_clippy_config::settings::Settings;
use whippy_evidence::Origin;

#[test]
fn reports_standard_calls_and_honors_test_configuration() {
    let invocation = example(false);
    let settings = Settings::default();
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::dbg",
            &settings,
            Target::Normal
        )
        .is_some()
    );
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::macros::dbg",
            &settings,
            Target::Normal
        )
        .is_some()
    );
    assert!(
        check(
            &invocation,
            Origin::Local,
            "std::dbg",
            &settings,
            Target::Normal
        )
        .is_none()
    );
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::format",
            &settings,
            Target::Normal
        )
        .is_none()
    );
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::dbg",
            &settings,
            Target::Test
        )
        .is_some()
    );

    let mut settings = settings;
    settings.allow_dbg_in_tests = true;
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::dbg",
            &settings,
            Target::Test
        )
        .is_none()
    );
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::dbg",
            &settings,
            Target::Normal
        )
        .is_some()
    );
}
