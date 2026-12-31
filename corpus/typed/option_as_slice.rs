#![warn(clippy::manual_option_as_slice)]
#![allow(dead_code)]

fn conversions(value: Option<u8>) {
    let _ = match value.as_ref() {
        Some(item) => std::slice::from_ref(item),
        None => &[],
    }; // control: match-branches

    let _ = if let Some(item) = value.as_ref() {
        std::slice::from_ref(item)
    } else {
        &[]
    }; // control: if-let-branches

    let _ = value.as_ref().map_or(&[][..], std::slice::from_ref); // control: map-or-explicit
    let _ = value.as_ref().map_or_else(Default::default, std::slice::from_ref); // control: map-or-else-default
    let _ = value.as_ref().map(std::slice::from_ref).unwrap_or_default(); // control: map-default
    let _ = value
        .as_ref()
        .map_or_else(|| &[9][..0], std::slice::from_ref); // control: map-or-else-empty-range
    {
        use std::slice::from_ref as one_ref;
        let _ = value
            .as_ref()
            .map_or_else(<&[_]>::default, one_ref); // control: aliased-from-ref
    }
}

struct LocalOption;

impl LocalOption {
    fn as_ref(&self) -> Option<&u8> {
        None
    }
}

fn from_ref<T>(value: &T) -> &[T] {
    std::slice::from_ref(value)
}

fn quiet_controls(value: Option<u8>, local: LocalOption, other: &u8) {
    let _ = value.as_ref().map_or(&[0][..], std::slice::from_ref);
    let _ = match value.as_ref() {
        Some(item) => std::slice::from_ref(other),
        None => &[],
    };
    let _ = match value.as_ref() {
        Some(0) => &[],
        Some(item) => std::slice::from_ref(item),
        None => &[],
    };
    let _ = local.as_ref().map_or(&[][..], std::slice::from_ref);
    let _ = value.as_ref().map_or_else(Default::default, from_ref);
}

#[allow(clippy::manual_option_as_slice)]
fn suppressed(value: Option<u8>) {
    let _ = value.as_ref().map_or(&[][..], std::slice::from_ref);
}

fn borrowed(value: &Option<u8>) {
    let _ = value.as_ref().map_or(&[][..], std::slice::from_ref);
}

fn main() {}
