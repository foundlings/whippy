use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowered(source: &str) -> Vec<String> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .map(|site| site.range)
        .map(|range| parsed.tree().syntax().text().slice(range).to_string())
        .collect()
}

#[test]
fn lowers_last_use_clones_in_push_and_plain_assignment_statements() {
    let source = r#"
        use std::path::PathBuf;
        fn push(mut target: Vec<String>) {
            let source = String::new();
            target.push(source.clone());
        }
        fn assign(mut target: String) {
            let source = String::new();
            target = source.clone();
        }
        fn path_push(mut target: Vec<PathBuf>) {
            let source = PathBuf::new();
            target.push(source.clone());
        }
    "#;
    let results = lowered(source);
    assert_eq!(results.len(), 3);
    assert!(results.iter().all(|result| result.ends_with(".clone()")));
}

#[test]
fn rejects_later_reads_captures_and_nonmatching_statement_shapes() {
    let source = r#"
        fn rejected(mut target: Vec<String>, mut holder: Holder) {
            let later = String::new();
            target.push(later.clone());
            consume(&later);
            let captured = String::new();
            target.push(captured.clone());
            println!("{captured}");
            let field = String::new();
            holder.value = field.clone();
            let compound = String::new();
            target.push(compound.clone());
            target.len() += compound.clone().len();
            let separated = String::new();
            consume(&separated);
            target.push(separated.clone());
        }
        struct Holder { value: String }
        fn consume(_: &String) {}
    "#;
    assert!(lowered(source).is_empty());
}

#[test]
fn requires_adjacent_immutable_binding_and_distinct_simple_destination() {
    let source = r#"
        fn rejected(mut target: Vec<String>) {
            let mut mutable = String::new();
            target.push(mutable.clone());
            let source = String::new();
            let gap = 1;
            target.push(source.clone());
            let same = String::new();
            same.push(same.clone());
        }
    "#;
    assert!(lowered(source).is_empty());
}

#[test]
fn lowers_last_use_clones_of_owned_tuple_fields() {
    let source = r#"
        use std::{ffi::OsString, path::PathBuf};
        fn owned() {
            let text = (String::new(),);
            let _text = text.0.clone();
            let path = (PathBuf::new(),);
            let _path = path.0.clone();
            let name = (OsString::new(),);
            let _name = name.0.clone();
        }
    "#;
    let results = lowered(source);
    assert_eq!(results.len(), 3);
    assert!(results.iter().all(|result| result.ends_with(".clone()")));
}

#[test]
fn lowers_clone_before_standard_path_join_and_rejects_tuple_use_errors() {
    let source = r#"
        use std::path::PathBuf;
        fn joined() {
            let base = PathBuf::new();
            let _child = base.clone().join("child");
        }
        fn rejected() {
            let borrowed = &(String::new(),);
            let _borrowed = borrowed.0.clone();
            let live = (String::new(),);
            let _copy = live.0.clone();
            consume(&live.0);
            let separated = (String::new(),);
            let gap = 1;
            let _separated = separated.0.clone();
            let _ = gap;
        }
        fn consume(_: &String) {}
    "#;
    let results = lowered(source);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0], "base.clone()");
}
