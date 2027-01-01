use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn asks_about_written_shared_and_mutable_iterator_methods() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        "pub struct Items; impl Items { pub fn iter(&self) -> std::vec::IntoIter<u8> { Vec::new().into_iter() } pub fn iter_mut(&mut self) -> std::vec::IntoIter<u8> { Vec::new().into_iter() } }",
        Edition::Edition2024,
    )
    .tree();
    let implementation = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .next()
        .ok_or("control includes an impl")?;
    let methods = implementation
        .assoc_item_list()
        .into_iter()
        .flat_map(|items| items.assoc_items())
        .filter_map(|item| match item {
            ast::AssocItem::Fn(method) => Some(method),
            _ => None,
        })
        .filter_map(|method| super::Site::lower(&implementation, &method))
        .collect::<Vec<_>>();
    let mut sites = methods.into_iter();
    let shared = sites.next().ok_or("control includes iter")?;
    let mutable = sites.next().ok_or("control includes iter_mut")?;
    assert!(sites.next().is_none());
    assert_eq!(
        shared.message(),
        "`iter` method without an `IntoIterator` impl for `&Items`"
    );
    assert_eq!(
        mutable.message(),
        "`iter_mut` method without an `IntoIterator` impl for `&mut Items`"
    );
    for site in [shared, mutable] {
        let fact = Fact {
            ask: site.ask(),
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        };
        assert!(site.check(&Facts::from_iter([fact])).is_some());
    }
    Ok(())
}

#[test]
fn rejects_methods_with_negative_or_missing_worker_evidence() {
    let source = SourceFile::parse(
        "pub struct Items; impl Items { pub fn iter(&self) -> std::vec::IntoIter<u8> { Vec::new().into_iter() } }",
        Edition::Edition2024,
    )
    .tree();
    let implementation = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .next();
    let method = implementation
        .as_ref()
        .into_iter()
        .flat_map(|implementation| implementation.assoc_item_list())
        .flat_map(|items| items.assoc_items())
        .find_map(|item| match item {
            ast::AssocItem::Fn(method) => Some(method),
            _ => None,
        });
    let site = implementation
        .as_ref()
        .zip(method.as_ref())
        .and_then(|(implementation, method)| super::Site::lower(implementation, method));
    assert!(site.is_some());
    let Some(site) = site else {
        return;
    };
    let negative = Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(false),
    };
    assert!(site.check(&Facts::from_iter([negative])).is_none());
    assert!(site.check(&Facts::default()).is_none());
}
