use super::check;
use crate::{InvocationConstContext, Target, example, written_source};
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
    runtime_const_fn.const_context = InvocationConstContext::CallableInConst;
    assert!(
        check(
            &runtime_const_fn,
            Origin::Builtin,
            "std::panic_2021",
            &settings,
            Target::Normal
        )
        .is_some()
    );
    settings.allow_panic_in_tests = true;
    assert!(!found(
        false,
        Origin::Builtin,
        "std::panic_2021",
        &settings,
        Target::Test
    ));
}

#[test]
fn const_context_uses_the_nearest_runtime_boundary() {
    let contexts = written_source(
        "const fn runtime() { panic!(); const { panic!(); } } const ALWAYS: () = panic!(); static VALUE: () = panic!(); fn ordinary() { panic!(); }",
    )
    .into_iter()
    .map(|invocation| invocation.const_context)
    .collect::<Vec<_>>();
    assert_eq!(
        contexts,
        [
            InvocationConstContext::CallableInConst,
            InvocationConstContext::Always,
            InvocationConstContext::Always,
            InvocationConstContext::Always,
            InvocationConstContext::Runtime,
        ]
    );
}
