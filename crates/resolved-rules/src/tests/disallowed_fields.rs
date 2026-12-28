#![allow(clippy::indexing_slicing)]
use whippy_clippy_config::settings::Settings;

#[test]
fn field_restriction_configuration_is_read() -> Result<(), toml::de::Error> {
    let settings: Settings = toml::from_str("disallowed-fields = ['std::ops::Range::start']")?;
    assert_eq!(settings.disallowed_fields[0].path, "std::ops::Range::start");
    Ok(())
}
