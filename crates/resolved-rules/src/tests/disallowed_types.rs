use super::check;
use crate::{Kind, Reference};
use whippy_clippy_config::settings::Settings;
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn only_a_listed_resolution_of_a_fitting_reference() -> Result<(), toml::de::Error> {
    let settings: Settings = toml::from_str("disallowed-types = ['a::b']")?;
    let reference = |kind| Reference {
        kind,
        name: "b".into(),
        qualifier: None,
        import_as: None,
        asked: ra_ap_syntax::TextRange::new(0.into(), 4.into()),
        range: ra_ap_syntax::TextRange::new(0.into(), 4.into()),
        local_msrv: Some(crate::written_msrv::Msrv::Unspecified),
    };
    let resolved = |path: Option<&str>| {
        std::iter::once(Fact {
            ask: reference(Kind::Path).ask(),
            provenance: Provenance::Source,
            answer: Answer::Listed(path.map(str::to_owned)),
        })
        .collect::<Facts>()
    };
    let found = |kind, path| check(&reference(kind), &resolved(path), &settings).is_some();
    assert!(found(Kind::Path, Some("a::b")));
    assert!(!found(Kind::Path, Some("c::d")));
    assert!(!found(Kind::Path, None));
    assert!(!found(Kind::Method, Some("a::b")));
    Ok(())
}
