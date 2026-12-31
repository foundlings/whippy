use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn copy_clone_questions_are_only_asked_for_a_non_canonical_method() {
    let source = SourceFile::parse(
        "impl Clone for Entry {
             fn clone(&self) -> Self { (*self) }
             fn clone_from(&mut self, rhs: &Self) { *self = *rhs; }
         }
         impl Clone for Other {
             fn clone(&self) -> Self { { *self } }
         }
         #[automatically_derived]
         impl Clone for Derived {
             fn clone(&self) -> Self { todo!() }
         }",
        Edition::Edition2024,
    )
    .tree();
    let mut found = Vec::new();
    for implementation in source.syntax().descendants().filter_map(ast::Impl::cast) {
        for function in implementation
            .syntax()
            .descendants()
            .filter_map(ast::Fn::cast)
        {
            if let Some(site) = super::lower(&implementation, &function) {
                found.push(
                    source
                        .syntax()
                        .text()
                        .slice(site.active_range())
                        .to_string(),
                );
            }
        }
    }
    assert_eq!(
        found,
        [
            "fn clone_from(&mut self, rhs: &Self) { *self = *rhs; }",
            "{ { *self } }"
        ]
    );
}

#[test]
fn explicit_returns_depend_on_the_implicit_return_level() {
    let source = SourceFile::parse(
        "impl Clone for Entry { fn clone(&self) -> Self { return (*self); } }",
        Edition::Edition2024,
    )
    .tree();
    let required = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .find_map(|implementation| {
            implementation
                .syntax()
                .descendants()
                .filter_map(ast::Fn::cast)
                .find_map(|method| super::lower(&implementation, &method))
        })
        .and_then(|site| site.required_allow);
    assert_eq!(
        required.map(|lint| lint.name),
        Some("clippy::implicit_return")
    );
}

#[test]
fn clone_from_removal_uses_the_copy_proof_and_deletes_the_written_method() {
    let source = SourceFile::parse(
        "impl Clone for Entry { fn clone_from(&mut self, rhs: &Self) { *self = *rhs; } }",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .flat_map(|implementation| {
            implementation
                .syntax()
                .descendants()
                .filter_map(ast::Fn::cast)
                .filter_map(|method| super::lower(&implementation, &method))
                .collect::<Vec<_>>()
        })
        .collect();
    let [site] = sites.as_slice() else {
        assert_eq!(sites.len(), 1);
        return;
    };
    let edit = site.body_edit.as_ref();
    assert!(edit.is_some(), "expected a clone_from deletion");
    let Some(edit) = edit else {
        return;
    };
    assert!(matches!(edit, crate::trait_impl::BodyEdit::Remove(_)));
    assert_eq!(
        source.syntax().text().slice(edit.range()).to_string(),
        "fn clone_from(&mut self, rhs: &Self) { *self = *rhs; }"
    );
    assert_eq!(
        site.edit_question().map(|ask| ask.want),
        Some(whippy_evidence::Want::TraitImplementation(
            whippy_evidence::ImplementationCheck::CloneOnCopy
        ))
    );
}
