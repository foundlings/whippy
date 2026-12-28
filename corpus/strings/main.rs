#![allow(unused)]
#![warn(clippy::non_ascii_literal, clippy::needless_raw_strings, clippy::needless_raw_string_hashes)]

fn main() {
    let octal_pair = "x\071\06!";
    let octal_byte = b"y\014";
    let non_octal = "\08\0\\071";
    let raw_octal = r"\071";
    let invisible = "a​b­c";
    let escaped = "a\u{200b}b\u{ad}c";
    let visible = 'λ';
    let ascii = '\u{3bb}';
    let raw_bytes = br"badge";
    let raw_c = cr#"badge"#;
    let hashes = r###"a "# b"###;
    let needed_hashes = r##"a "# b"##;
    let bytes = &[b'O', b'K'];
    let byte_single = [b'\n'];
    let numeric = &[b'O', 75];
    let repeat = [b'O'; 2];
    let commented = [b'O', /* preserve me */ b'K'];
    let character = ('X') as u8;
    let wide = '\n' as u16;
    let not_character = b'X' as u8;
    let raw_quotes = r#""quoted""#;
    let raw_backslash = r"\path";
    let narrow_unicode = '🦀' as u8;
    suppressed();
    escalated();
}

#[allow(clippy::octal_escapes, clippy::invisible_characters, clippy::non_ascii_literal,
        clippy::needless_raw_strings, clippy::needless_raw_string_hashes,
        clippy::byte_char_slices, clippy::char_lit_as_u8)]
fn suppressed() {
    let _ = "\073";
    let _ = "x​";
    let _ = r#"plain"#;
    let _ = r#"\path"#;
    let _ = &[b'O', b'K'];
    let _ = '!' as u8;
}

#[deny(clippy::octal_escapes, clippy::char_lit_as_u8)]
fn escalated() {
    let _ = "\017";
    let _ = 'Q' as u8;
}

fn format_controls() {
    std::print!("x⁠");
    std::println!(r#"a label"#);
    std::println!("{}", "p\065");
    std::println!("{item}", item = r#"é"#);
    macro_rules! print { ($value:literal) => { () } }
    print!("ignored⁠");
}

fn cast_aliases() {
    type Octet = core::primitive::u8;
    let _ = ('Z') as Octet;
    let _ = '\t' as core::primitive::u8;
    #[allow(non_camel_case_types)]
    type u8 = u16;
    let _ = 'N' as u8;
}
