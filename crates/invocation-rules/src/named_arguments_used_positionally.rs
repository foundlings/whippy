use crate::{
    format_calls::{Check, Format},
    format_template::{Use, Value},
};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "named_arguments_used_positionally",
    groups: &[],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn checks(format: &Format<'_>) -> Vec<Check> {
    if format.template.usage.contains(&Use::Unused) || !well_ordered(format.names) {
        return Vec::new();
    }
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
                placeholder.positional
                    && matches!(placeholder.value, Value::Argument(argument) if argument == index)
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

fn well_ordered(names: &[Option<String>]) -> bool {
    let first_named = names
        .iter()
        .position(Option::is_some)
        .unwrap_or(names.len());
    let mut seen = std::collections::HashSet::new();
    names
        .iter()
        .skip(first_named)
        .all(|name| name.as_deref().is_some_and(|name| seen.insert(name)))
}

#[cfg(test)]
#[path = "tests/named_arguments_used_positionally.rs"]
mod tests;
