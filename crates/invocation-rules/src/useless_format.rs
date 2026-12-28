use ra_ap_syntax::TextRange;
use whippy_evidence::FormatCapture;
use crate::{
    format_calls::{Check, Format},
    format_template::Spec,
};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::useless_format",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn check(format: &Format<'_>, borrowed: Option<TextRange>) -> Vec<Check> {
    let finding = |range, evidence| Check {
        lint: &LINT,
        message: "useless use of `format!`",
        range,
        evidence,
    };
    match format.template.placeholders.as_slice() {
        [] if format.explicit_count() == 0 => {
            let range = borrowed
                .filter(|_| format.template.literal_text)
                .unwrap_or(format.range);
            vec![finding(range, None)]
        },
        [field]
            if field.spec == Spec::Plain
                && !format.template.literal_text
                && format.explicit_count() <= 1 =>
        {
            if let Some(borrowed) = borrowed {
                format
                    .type_of(&field.value, FormatCapture::Str)
                    .into_iter()
                    .map(|ask| finding(borrowed, Some(ask)))
                    .chain(
                        format
                            .type_of(&field.value, FormatCapture::String)
                            .into_iter()
                            .map(|ask| finding(format.range, Some(ask))),
                    )
                    .collect()
            } else {
                [FormatCapture::Str, FormatCapture::String]
                    .into_iter()
                    .filter_map(|kind| format.type_of(&field.value, kind))
                    .map(|ask| finding(format.range, Some(ask)))
                    .collect()
            }
        },
        _ => Vec::new(),
    }
}

#[cfg(test)]
#[path = "tests/useless_format.rs"]
mod tests;
