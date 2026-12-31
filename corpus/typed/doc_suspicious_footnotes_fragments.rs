#![warn(clippy::doc_suspicious_footnotes)]
#![allow(dead_code)]

#[doc = r#"Raw missing [^1]."#] // target
#[doc = r#"Resolved [^2]."#]
#[doc = r#"[^2]: Defined in another attribute."#]
#[doc = r#"Cross-fragment [^6]."#]
#[doc = "[^6]: Defined in a cooked attribute.\n"]
#[doc = r#"Raw missing [^5]."#] // target fragment
#[doc = r"Also escaped \[^5]."]
pub fn raw_fragments() {}

#[doc = "Café resolved [^3].\n\n[^3]: Defined after an escaped newline.\n\nCooked missing [^4]."] // target
#[doc = "Escaped backslash \\[^7] and inline code `[^8]`." ]
#[doc = "Two escaped backslashes \\\\[^12]."]
#[doc = r#"Oversized [^9999999999999999999999999999999999999999999999999999999999999999]."#]
pub fn cooked_fragments() {}

#[allow(clippy::doc_suspicious_footnotes)]
#[doc = r#"Allowed [^10]."#]
pub fn locally_allowed() {}

#[expect(clippy::doc_suspicious_footnotes)]
#[doc = r#"Expected [^11]."#]
pub fn locally_expected() {}

fn main() {}
