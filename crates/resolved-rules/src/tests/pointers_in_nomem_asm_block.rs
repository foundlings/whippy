use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn asks_only_for_input_operands_in_nomem_asm() {
    let parsed = SourceFile::parse(
        r#"fn f(pointer: *const u8) { unsafe {
            core::arch::asm!("{pointer}", pointer = in(reg) pointer, in(reg) 3, out(reg) _, options(nomem));
            core::arch::asm!("{pointer}", pointer = in(reg) pointer, options(readonly));
        } }"#,
        Edition::CURRENT,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
}
