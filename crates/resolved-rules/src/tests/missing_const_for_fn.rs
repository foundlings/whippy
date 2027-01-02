use super::*;
use ra_ap_syntax::{Edition, SourceFile, TextRange};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn suggests_const_for_simple_free_functions_at_the_correct_insertion_point() {
    let found = sites(
        "fn value() -> i32 { 3 }\npub fn local() -> u8 { let x = 4; x }\nunsafe fn raw() -> u32 { 8 }\nfn identity<T>(v: T) -> T { v }",
    );
    assert_eq!(found.len(), 4);
    assert_eq!(
        found.iter().map(|site| site.insertion).collect::<Vec<_>>(),
        vec![
            TextRange::empty(0.into()),
            TextRange::empty(27.into()),
            TextRange::empty(62.into()),
            TextRange::empty(91.into()),
        ]
    );
}

#[test]
fn rejects_ineligible_functions_and_old_msrv() {
    let found = sites(
        "#[clippy::msrv = \"1.45\"]\nfn old() -> i32 { 1 }\n#[clippy::msrv = \"1.46\"]\nfn current() -> i32 { 2 }\nconst fn already() -> i32 { 3 }\nfn dynamic() -> usize { std::env::args().len() }\nfn with_const<const N: usize>() -> usize { N }\ntrait Value { fn trait_body() -> i32 { 4 } }\n#[test] fn test_body() -> i32 { 5 }\n#[cfg(test)] mod tests { fn hidden() -> i32 { 6 } }\n",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(
        found.first().map(|site| site.insertion),
        Some(TextRange::empty(72.into()))
    );
}

#[test]
fn rejects_macros_and_unsupported_generic_bounds() {
    let found = sites(
        "macro_rules! make { () => { fn generated() -> i32 { 1 } } }\nmake!();\nfn bounded<T: Copy>(value: T) -> T { value }\nfn opaque<T: SomeTrait>(value: T) -> T { value }\n",
    );
    assert!(found.is_empty());
}

#[test]
fn suggests_const_for_shared_borrowed_array_identity_methods_only() {
    let found = sites(
        "struct Reader; impl Reader { fn borrow<'a, T, const N: usize>(&self, data: &'a [T; N]) -> &'a [T; N] { data } pub fn bytes<'a, const N: usize>(&self, data: &'a [u8; N]) -> &'a [u8; N] { data } fn noisy<'a, T, const N: usize>(&self, data: &'a [T; N]) -> &'a [T; N] { println!(\"read\"); data } fn changed<'a, T, const N: usize>(&self, data: &'a [T; N]) -> &'a [T; N] { &data[0..] } fn mutable<'a, T, const N: usize>(&mut self, data: &'a [T; N]) -> &'a [T; N] { data } } trait Read { fn get<'a, const N: usize>(&self, data: &'a [u8; N]) -> &'a [u8; N]; } impl Read for Reader { fn get<'a, const N: usize>(&self, data: &'a [u8; N]) -> &'a [u8; N] { data } }",
    );
    assert_eq!(found.len(), 2);
    assert_eq!(
        found
            .iter()
            .map(|site| site.edit(None, Some((1, 51))).map(|edit| edit.replacement))
            .collect::<Vec<_>>(),
        vec![Some("const ".to_owned()), Some(" const".to_owned())]
    );
    assert!(
        found
            .iter()
            .all(|site| site.edit(None, Some((1, 50))).is_none())
    );
}

#[test]
fn suggests_const_for_inherent_owned_record_moves_with_msrv_checks() {
    let found = sites(
        "struct Batch { values: Vec<String> } impl Batch { pub fn wrap(values: Vec<String>) -> Self { Self { values } } #[clippy::msrv = \"1.45\"] fn old(items: Vec<String>) -> Self { Self { values: items } } fn unused(items: Vec<String>) -> Self { Self { values: Vec::new() } } fn borrowed(items: &Vec<String>) -> Self { Self { values: items.clone() } } } trait Factory { fn make(items: Vec<String>) -> Self; }",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0]
            .edit(None, Some((1, 45)))
            .map(|edit| edit.replacement),
        None
    );
    assert_eq!(
        found[0]
            .edit(None, Some((1, 46)))
            .map(|edit| edit.replacement),
        Some(" const".to_owned())
    );
}

#[test]
fn requires_standard_constructor_evidence_for_empty_string_and_vectors() {
    use whippy_evidence::{StandardItem, Want};

    let found = sites(
        "fn string() -> String { String::new() } struct Batch { values: Vec<String> } impl Batch { fn empty() -> Self { Self { values: Vec::new() } } fn from_values(values: Vec<String>) -> Self { Self { values } } } struct Other { text: String, values: Vec<String> } impl Other { fn with_text(text: String) -> Self { let values = Vec::new(); Self { text, values } } fn with_extra(text: String) -> Self { let values = Vec::new(); let _ = std::process::id(); Self { text, values } } } struct Custom; impl Custom { fn new() -> Self { Self } } struct Allocated { values: Vec<String> } impl Allocated { fn capacity() -> Self { Self { values: Vec::with_capacity(0) } } }",
    );
    assert_eq!(found.len(), 4);
    assert_eq!(
        found
            .iter()
            .filter_map(Site::questions)
            .map(|ask| ask.want)
            .collect::<Vec<_>>(),
        vec![
            Want::StandardItem(StandardItem::StringNew),
            Want::StandardItem(StandardItem::VecNew),
            Want::StandardItem(StandardItem::VecNew),
        ]
    );
}

#[test]
fn respects_configuration_and_manifest_before_emitting_const() {
    let found = sites("unsafe fn raw() -> u32 { 8 }");
    assert_eq!(found.len(), 1);
    for site in found {
        assert!(site.edit(None, Some((1, 45))).is_none());
        assert!(site.edit(Some("1.45"), Some((1, 46))).is_none());
        let edit = site.edit(None, Some((1, 46)));
        assert_eq!(
            edit.as_ref().map(|e| e.replacement.as_str()),
            Some("const ")
        );
        assert_eq!(edit.map(|e| e.range), Some(TextRange::empty(0.into())));
    }
}

#[test]
fn skips_opaque_inputs_and_macro_generated_types() {
    let found =
        sites("fn opaque(x: impl Copy) -> impl Copy { x }\nfn indirect(x: ty!()) -> ty!() { x }");
    assert!(found.is_empty());
}

#[test]
fn suggests_const_for_empty_supported_extern_abis_with_exact_versions() {
    let found = sites(
        "unsafe extern \"C\" fn explicit() {}\n#[allow(missing_abi)] extern fn implicit() {}\nextern \"C-unwind\" fn unwind() {}\npub extern \"system\" fn platform() {}\nextern \"system-unwind\" fn system_unwind() {}\nextern \"Rust\" fn rust_abi() {}\nextern \"stdcall\" fn unknown() {}\nextern \"C\" fn takes(value: u32) {}\nextern \"C\" fn runtime() { println!(\"work\"); }\nunsafe extern \"C\" { fn imported(); }\n",
    );
    assert_eq!(found.len(), 5);
    for (site, (minimum, replacement)) in found.iter().zip([
        (62, "const "),
        (62, "const "),
        (83, "const "),
        (83, " const"),
        (83, "const "),
    ]) {
        assert!(site.edit(None, Some((1, minimum - 1))).is_none());
        assert_eq!(
            site.edit(None, Some((1, minimum)))
                .map(|e| e.replacement)
                .as_deref(),
            Some(replacement)
        );
    }
}

#[test]
fn applies_written_and_configured_msrv_gates_to_extern_abis() {
    let found = sites(
        "#[clippy::msrv = \"1.61\"] extern \"C\" fn old_c() {}\n#[clippy::msrv = \"1.62\"] extern \"C\" fn current_c() {}\n#[clippy::msrv = \"1.82\"] extern \"system\" fn old_system() {}\n#[clippy::msrv = \"1.83\"] extern \"system\" fn current_system() {}\nextern \"C\" fn configured() {}\n",
    );
    assert_eq!(found.len(), 3);
    let [current_c, current_system, configured] = found.as_slice() else {
        return;
    };
    assert!(current_c.edit(None, Some((1, 61))).is_some());
    assert!(current_system.edit(None, Some((1, 82))).is_some());
    assert!(configured.edit(None, Some((1, 61))).is_none());
    assert!(configured.edit(Some("1.61"), Some((1, 99))).is_none());
    assert!(configured.edit(Some("1.62"), Some((1, 1))).is_some());
    assert!(
        configured
            .edit(Some("not-a-version"), Some((1, 99)))
            .is_none()
    );
}

#[test]
fn suggests_const_for_single_primitive_mutable_integer_updates_at_msrv_183() {
    let found = sites(
        "fn add(value: &mut i32) { *value += 2; }\nfn subtract(value: &mut u64) { *value -= 1u64; }\n#[clippy::msrv = \"1.82\"] fn old(value: &mut i32) { *value += 1; }\n#[clippy::msrv = \"1.83\"] fn current(value: &mut i32) { *value -= 1; }",
    );
    assert_eq!(found.len(), 3);
    let [add, subtract, current] = found.as_slice() else {
        return;
    };
    assert!(add.edit(None, Some((1, 82))).is_none());
    assert_eq!(
        add.edit(None, Some((1, 83))).map(|edit| edit.replacement),
        Some("const ".to_owned())
    );
    assert_eq!(
        subtract
            .edit(None, Some((1, 83)))
            .map(|edit| edit.replacement),
        Some("const ".to_owned())
    );
    assert_eq!(
        current
            .edit(None, Some((1, 82)))
            .map(|edit| edit.replacement),
        Some("const ".to_owned())
    );
}

#[test]
fn rejects_nearby_mutable_integer_update_shapes() {
    let found = sites(
        "fn call(value: &mut i32) { *value += update(); }\nfn extra(value: &mut i32) { let _ = 1; *value += 1; }\nfn other(value: &mut Counter) { *value += 1; }\nfn not_deref(value: &mut i32) { value += 1; }\nfn local(value: &mut i32) { *value += amount!(); }\nfn qualified(value: &mut crate::i32) { *value += 1; }\nfn multiple(value: &mut i32, other: i32) { *value += 1; }",
    );
    assert!(found.is_empty());
}

#[test]
fn arithmetic_tails_require_integer_evidence() {
    let found = sites(
        r#"
        fn add(n: u32) -> u32 { n + 2 }
        fn sub(n: i8) -> i8 { n - 1 }
        fn scale(n: usize) -> usize { n * 4 }
        fn dynamic(n: u32) -> u32 { n + other() }
        fn extra(n: i8) -> i8 { run(); n - 1 }
        fn generic<T>(n: T) -> T { n + 2 }
        fn other(n: u8) -> u8 { X + 1 }
        fn different(n: u8) -> u16 { n + 1 }
        #[clippy::msrv = "1.45"]
        fn old(n: u32) -> u32 { n + 2 }
    "#,
    );
    assert_eq!(found.len(), 3);
    for site in found {
        assert_eq!(site.questions().map(|q| q.want), Some(Want::Type));
        assert!(!site.supported_update(None));
        assert!(!site.supported_update(Some(&whippy_evidence::Facts::default())));
    }
}

#[test]
fn array_returns_need_copy_evidence_and_an_in_bounds_literal() {
    let found = sites(
        r#"
        fn first<T: Copy>(a: [T; 1]) -> T { a[0] }
        fn last<A: Copy>(a: [A; 4]) -> A { a[3] }
        fn empty<T: Copy>(a: [T; 0]) -> T { a[0] }
        fn past<T: Copy>(a: [T; 2]) -> T { a[2] }
        fn dynamic<T: Copy>(a: [T; 4]) -> T { a[index()] }
        fn other<T: Copy>(a: [T; 1]) -> T { b[0] }
        fn generic<T: Copy, const N: usize>(a: [T; N]) -> T { a[0] }
        fn custom<T: Copy>(a: Custom<T>) -> T { a[0] }
        fn unbounded<T>(a: [T; 1]) -> T { a[0] }
    "#,
    );
    assert_eq!(found.len(), 2);
    for site in found {
        assert_eq!(site.questions().map(|q| q.want), Some(Want::CopyValue));
        assert!(!site.supported_update(None));
        assert!(!site.supported_update(Some(&whippy_evidence::Facts::default())));
    }
}
