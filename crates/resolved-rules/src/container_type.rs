//! Canonical standard collection paths used by collection idiom checks.
use whippy_evidence::{Answer, Origin, Type};

pub(crate) fn is_builtin(answer: Option<&Answer>, paths: &[&str]) -> bool {
    let Some(Answer::Type(ty)) = answer else {
        return false;
    };
    let mut current = ty;
    while let Type::Reference(inner) = current {
        current = inner;
    }
    matches!(current, Type::Adt { origin: Origin::Builtin, path, .. } if paths.contains(&path.as_str()))
}

pub(crate) fn is_map(answer: Option<&Answer>) -> bool {
    is_builtin(
        answer,
        &[
            "collections::hash::map::HashMap",
            "collections::btree::map::BTreeMap",
        ],
    )
}

pub(crate) fn is_vector(answer: Option<&Answer>) -> bool {
    is_builtin(answer, &["vec::Vec"])
}

pub(crate) fn is_primitive_vector(answer: Option<&Answer>) -> bool {
    let Some(Answer::Type(ty)) = answer else {
        return false;
    };
    let mut current = ty;
    while let Type::Reference(inner) = current {
        current = inner;
    }
    let Type::Adt {
        origin: Origin::Builtin,
        path,
        arguments,
    } = current
    else {
        return false;
    };
    path == "vec::Vec"
        && matches!(arguments.first(), Some(Type::Integer(_)))
}

pub(crate) fn is_clearable(answer: Option<&Answer>) -> bool {
    is_builtin(
        answer,
        &[
            "vec::Vec",
            "collections::vec_deque::VecDeque",
            "string::String",
            "ffi::os_str::OsString",
        ],
    )
}
