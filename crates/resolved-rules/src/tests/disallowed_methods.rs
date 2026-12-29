use super::check;
use crate::{Kind, Reference};
use whippy_clippy_config::settings::Settings;
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn only_a_listed_resolution_of_a_fitting_reference() -> Result<(), toml::de::Error> {
    let settings: Settings = toml::from_str("disallowed-methods = ['a::b']")?;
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
    assert!(!found(Kind::Import, Some("a::b")));
    Ok(())
}

#[test]
fn an_associated_path_has_to_show_its_type() -> Result<(), toml::de::Error> {
    let settings: Settings = toml::from_str("disallowed-methods = ['a::Client::new']")?;
    let renames = [("Client".to_owned(), "Http".to_owned())];
    let spellings = crate::Spellings::new(settings.disallowed_methods.iter(), renames.as_slice());
    let path = |qualifier: &str| Reference {
        kind: Kind::Path,
        name: "new".into(),
        qualifier: Some(qualifier.into()),
        import_as: None,
        asked: ra_ap_syntax::TextRange::new(0.into(), 4.into()),
        range: ra_ap_syntax::TextRange::new(0.into(), 4.into()),
        local_msrv: Some(crate::written_msrv::Msrv::Unspecified),
    };
    assert!(spellings.could_name(&path("Client")));
    assert!(spellings.could_name(&path("Http")));
    assert!(spellings.could_name(&path("Self")));
    assert!(!spellings.could_name(&path("Vec")));
    Ok(())
}
