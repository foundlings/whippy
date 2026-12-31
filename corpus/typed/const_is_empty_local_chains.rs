#![warn(clippy::const_is_empty)]
#![allow(dead_code)]

fn local_chains() {
    let empty = "";
    let empty_alias = empty;
    let _ = empty_alias.is_empty(); // target

    let text = "content";
    let text_alias = text;
    let _ = text_alias.is_empty(); // target

    let empty_bytes = b"";
    let empty_bytes_alias = empty_bytes;
    let _ = empty_bytes_alias.is_empty(); // target

    let byte_text = b"content";
    let byte_text_alias = byte_text;
    let _ = byte_text_alias.is_empty(); // target

    let active_cfg = "";
    #[cfg(not(target_os = "inexistent"))]
    let _ = active_cfg.is_empty(); // target

    let _ = "".is_empty(); // target
    let _ = b"content".is_empty(); // target
}

fn excluded_values(unknown: &str) {
    let mut mutable = "";
    let _ = mutable.is_empty();

    let mut reassigned = "";
    reassigned = "content";
    let _ = reassigned.is_empty();

    let conditional;
    if true {
        conditional = "";
    } else {
        conditional = "content";
    }
    let _ = conditional.is_empty();

    let shadowed = "";
    {
        let shadowed = if true { "" } else { "content" };
        let _ = shadowed.is_empty();
    }

    #[cfg(any())]
    let cfg_value = "";
    #[cfg(not(any()))]
    let cfg_value = "content";
    let _ = cfg_value.is_empty();

    let _ = unknown.is_empty();

    const NAMED: &str = "";
    let _ = NAMED.is_empty();

    #[cfg(any())]
    fn inactive_use() {
        let value = "";
        let _ = value.is_empty();
    }

    let _ = option_env!("WHIPPY_FIXTURE_UNUSED").unwrap_or_default().is_empty();
}

struct Lookalike;

impl Lookalike {
    fn is_empty(&self) -> bool {
        true
    }
}

fn user_method(value: &Lookalike) {
    let _ = value.is_empty();
}

#[allow(clippy::const_is_empty)]
fn allowed() {
    let value = "";
    let _ = value.is_empty();
}

#[expect(clippy::const_is_empty)]
fn expected() {
    let value = "content";
    let _ = value.is_empty();
}

fn main() {}
