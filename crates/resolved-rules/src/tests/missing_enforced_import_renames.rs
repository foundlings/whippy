#![allow(clippy::indexing_slicing)]
use whippy_clippy_config::settings::Settings;

#[test]
fn rename_configuration_is_typed() -> Result<(), toml::de::Error> {
    let settings: Settings =
        toml::from_str("enforced-import-renames = [{ path = 'a::Value', rename = 'JsonValue' }]")?;
    assert_eq!(settings.enforced_import_renames[0].rename, "JsonValue");
    Ok(())
}
