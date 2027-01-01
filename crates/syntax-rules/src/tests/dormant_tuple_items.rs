use super::WrittenItems;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn sites(source: &str) -> Vec<(String, bool)> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut written = WrittenItems::default();
    for node in tree.syntax().descendants() {
        written.observe(&node);
    }
    written
        .finish()
        .asks()
        .filter_map(|ask| {
            let start = usize::from(ra_ap_syntax::TextSize::from(ask.span.start));
            let end = usize::from(ra_ap_syntax::TextSize::from(ask.span.end));
            Some((
                source.get(start..end)?.to_owned(),
                ask.want == whippy_evidence::Want::DormantTupleItem,
            ))
        })
        .collect()
}

#[test]
fn asks_for_only_written_local_tuple_structs_and_private_inherent_methods() {
    let source = "struct Local(u8); impl Local { fn read(self) -> u8 { self.0 } }\n\
        pub(crate) struct CrateLocal(u8);\n\
        impl CrateLocal { fn read(self) -> u8 { self.0 } }\n\
        struct Generic<T>(T); impl<T> Generic<T> { fn read(self) {} }\n\
        struct Record { value: u8 }\n\
        struct Public(u8); impl Public { pub fn read(self) {} }\n\
        trait Trait { fn read(self); }\
        impl Trait for Local { fn read(self) {} }";

    assert_eq!(
        sites(source),
        [
            ("Local".to_owned(), true),
            ("read".to_owned(), true),
            ("CrateLocal".to_owned(), true),
            ("read".to_owned(), true),
            ("Public".to_owned(), true),
        ]
    );
}
