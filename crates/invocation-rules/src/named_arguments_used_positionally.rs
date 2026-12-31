use crate::{
    format_calls::{Check, Format},
    format_template::Value,
};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "named_arguments_used_positionally",
    groups: &[],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn checks(format: &Format<'_>) -> Vec<Check> {
    let mut checks = Vec::new();
    for (index, name) in format.names.iter().enumerate() {
        if name.is_none() {
            continue;
        }
        let uses = format
            .template
            .placeholders
            .iter()
            .filter(|placeholder| {
                matches!(placeholder.value, Value::Argument(argument) if argument == index)
            })
            .count();
        if uses != 1 {
            continue;
        }
        let Some(range) = format.name_ranges.get(index).copied().flatten() else {
            continue;
        };
        checks.push(Check {
            lint: &LINT,
            message: "named argument is referred to by position",
            range,
            evidence: None,
        });
    }
    checks
}

#[cfg(test)]
#[path = "tests/named_arguments_used_positionally.rs"]
mod tests;
