use super::check;
use crate::{example, Context, Evidence};
use whippy_evidence::{Definition, Origin, Owner};
use whippy_clippy_config::settings::Settings;

#[test]
fn only_builtin_option_in_an_enabled_context() {
    let option = |origin| Definition::Method {
        owner: Owner::Inherent {
            origin,
            path: "option::Option".into(),
        },
        name: "unwrap".into(),
    };
    let runtime = example(Context::Runtime);
    let constant = example(Context::Constant);
    let mut settings = Settings::default();
    let inspect = |site: &crate::Site, definition: Option<Definition>, settings: &Settings| {
        let evidence = Evidence {
            site,
            definition: definition.as_ref(),
            receiver: None,
        };
        check(&evidence, settings).map(|candidate| candidate.lint.name)
    };
    assert_eq!(
        inspect(&runtime, Some(option(Origin::Builtin)), &settings),
        Some("clippy::unwrap_used")
    );
    assert_eq!(
        inspect(&runtime, Some(option(Origin::Local)), &settings),
        None
    );
    assert_eq!(inspect(&runtime, None, &settings), None);
    assert_eq!(
        inspect(&constant, Some(option(Origin::Builtin)), &settings),
        None
    );
    settings.allow_unwrap_in_consts = false;
    assert_eq!(
        inspect(&constant, Some(option(Origin::Builtin)), &settings),
        Some("clippy::unwrap_used")
    );
}
