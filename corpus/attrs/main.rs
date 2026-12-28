#![warn(clippy::allow_attributes, clippy::allow_attributes_without_reason)]
#![warn(clippy::ignore_without_reason, clippy::should_panic_without_expect)]
#![warn(clippy::inline_always)]
#![allow(unused)]

fn main() {}

#[allow(unused)]
fn allowed() {}

#[allow(unused, reason = "maintains the signature")]
fn justified() {}

#[allow(clippy::allow_attributes, clippy::allow_attributes_without_reason)]
fn suppressed_allow() {
    #[allow(unused)]
    let _ = 1;
}

#[expect(unused)]
fn expected() {}

#[warn(unused)]
fn warning() {}

#[cfg_attr(any(), allow(unused))]
fn unexpanded() {}

mod nested {
    #[deny(clippy::allow_attributes)]
    #[allow(unused)]
    fn escalated() {}
}

#[test]
#[ignore]
fn pending() {}

#[test]
#[ignore = "waiting for support"]
fn paused() {}

#[test]
#[should_panic]
fn panics() {}

#[test]
#[should_panic = "explicit failure"]
fn panic_reason() {}

#[test]
#[should_panic(expected = "specific failure")]
fn expected_panic() {}

#[test]
#[allow(clippy::ignore_without_reason, clippy::should_panic_without_expect,
        clippy::allow_attributes, clippy::allow_attributes_without_reason)]
#[ignore]
#[should_panic]
fn suppressed_trial() {}

#[inline(always)]
fn strong_inline(n: u32) -> u32 { n + 1 }

#[inline(always)]
fn unreachable_inline() { unreachable!(); }

#[inline]
fn ordinary_inline() {}

trait Layout {
    #[inline]
    fn absent();

    #[inline]
    fn present() {}
}

#[repr(packed(2))]
pub struct Packed { left: u16, right: u32 }

#[repr(C)]
#[repr(packed)]
pub struct Qualified { left: u16, right: u32 }

#[deprecated(since = "later", note = "has a replacement")]
pub const OLD: u8 = 0;

#[deprecated(since = "1.2.3-alpha.1+build", note = "supported version")]
pub const RELEASE: u8 = 0;

#[deprecated(since = "TBD")]
pub const UNKNOWN: u8 = 0;

#[deprecated(note = "since")]
pub const LOOKALIKE: u8 = 0;
