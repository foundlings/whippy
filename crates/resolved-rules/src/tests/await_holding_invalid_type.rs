#![allow(clippy::indexing_slicing)]
use whippy_clippy_config::settings::Settings;

#[test]
fn invalid_held_type_setting_is_typed() -> Result<(), toml::de::Error> {
    let settings: Settings = toml::from_str("await-holding-invalid-types = ['example::Guard']")?;
    assert_eq!(
        settings.await_holding_invalid_types[0].path,
        "example::Guard"
    );
    Ok(())
}
