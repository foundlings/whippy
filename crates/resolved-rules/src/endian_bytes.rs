use ra_ap_syntax::{TextRange, TextSize};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts};

pub static BIG_ENDIAN_BYTES: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::big_endian_bytes",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub static HOST_ENDIAN_BYTES: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::host_endian_bytes",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub static LITTLE_ENDIAN_BYTES: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::little_endian_bytes",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

const PRIMITIVES: &[&str] = &[
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32",
    "f64", "f16", "f128",
];
const METHODS: &[&str] = &[
    "to_be_bytes",
    "from_be_bytes",
    "to_ne_bytes",
    "from_ne_bytes",
    "to_le_bytes",
    "from_le_bytes",
];

#[must_use]
pub fn lint(kind: crate::Kind, name: &str) -> Option<&'static whippy_levels::Lint<'static>> {
    if kind == crate::Kind::Import {
        return None;
    }
    match name {
        "to_be_bytes" | "from_be_bytes" => Some(&BIG_ENDIAN_BYTES),
        "to_ne_bytes" | "from_ne_bytes" => Some(&HOST_ENDIAN_BYTES),
        "to_le_bytes" | "from_le_bytes" => Some(&LITTLE_ENDIAN_BYTES),
        _ => None,
    }
}

#[must_use]
pub fn method_paths() -> Vec<String> {
    PRIMITIVES
        .iter()
        .flat_map(|primitive| {
            METHODS
                .iter()
                .map(move |method| format!("{primitive}::{method}"))
        })
        .collect()
}

#[must_use]
pub fn check(reference: &crate::Reference, facts: &Facts) -> Option<Candidate> {
    let lint = lint(reference.kind, &reference.name)?;
    let ask = reference.ask();
    let Answer::Listed(Some(path)) = facts.answer(ask.span, ask.want)? else {
        return None;
    };
    if !path.rsplit_once("::").is_some_and(|(owner, method)| {
        PRIMITIVES.contains(&owner) && method == reference.name.as_str()
    }) {
        return None;
    }
    let name_size = TextSize::of(&reference.name);
    let range = if reference.kind == crate::Kind::Method {
        TextRange::new(
            reference.range.start(),
            reference.range.start().checked_add(name_size)?,
        )
    } else {
        TextRange::new(
            reference.range.end().checked_sub(name_size)?,
            reference.range.end(),
        )
    };
    Some(Candidate {
        lint,
        range,
        message: match reference.name.as_str() {
            "to_be_bytes" => "use of `to_be_bytes`",
            "from_be_bytes" => "use of `from_be_bytes`",
            "to_ne_bytes" => "use of `to_ne_bytes`",
            "from_ne_bytes" => "use of `from_ne_bytes`",
            "to_le_bytes" => "use of `to_le_bytes`",
            _ => "use of `from_le_bytes`",
        },
    })
}

/// Each permitted byte order is a separate possible replacement.
#[must_use]
pub fn alternatives(
    candidate: &Candidate,
    name: &str,
    enabled: impl Fn(&whippy_levels::Lint<'static>) -> bool,
) -> Vec<Vec<crate::SourceEdit>> {
    let direction = if name.starts_with("from_") {
        "from"
    } else {
        "to"
    };
    [
        (&HOST_ENDIAN_BYTES, "ne"),
        (&LITTLE_ENDIAN_BYTES, "le"),
        (&BIG_ENDIAN_BYTES, "be"),
    ]
    .into_iter()
    .filter(|(lint, _)| lint.name != candidate.lint.name && !enabled(lint))
    .map(|(_, order)| {
        vec![crate::SourceEdit {
            range: candidate.range,
            replacement: format!("{direction}_{order}_bytes"),
        }]
    })
    .collect()
}

#[cfg(test)]
#[path = "tests/endian_bytes.rs"]
mod tests;
