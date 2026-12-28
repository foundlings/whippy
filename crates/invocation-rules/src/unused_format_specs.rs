use whippy_evidence::FormatCapture;
use crate::{
    format_calls::{Check, Format},
    format_template::Spec,
};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unused_format_specs",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn checks<'a>(format: &'a Format<'_>) -> impl Iterator<Item = Check> + 'a {
    format.template.placeholders.iter().filter_map(|field| {
        let range = format.source(field.range)?;
        match field.spec {
            Spec::RedundantWidth => Some(Check {
                lint: &LINT,
                message: "format width has no effect on the output for this format trait",
                range,
                evidence: None,
            }),
            Spec::Options => Some(Check {
                lint: &LINT,
                message: "format specifiers have no effect on `format_args!()`",
                range,
                evidence: Some(format.type_of(&field.value, FormatCapture::Arguments)?),
            }),
            Spec::Plain | Spec::Trait => None,
        }
    })
}

#[cfg(test)]
#[path = "tests/unused_format_specs.rs"]
mod tests;
