use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn root(text: &str) -> GreenNode {
    SourceFile::parse(text, Edition::Edition2024)
        .tree()
        .syntax()
        .green()
        .to_owned()
}

#[test]
fn compares_complete_tree_including_trivia_and_utf8() -> Result<(), Error> {
    let source = "mod café { /* fn fake */ fn f() { let s = r#\"a+b\"#; let x = 1+2; } }";
    let tree = root(source);
    let expected = SyntaxNode::new_root(tree.clone());
    with_tree(&tree, |access| {
        let mut pending = vec![access.root];
        let mut actual = Vec::new();
        while let Some(handle) = pending.pop() {
            let row = (access.query)(handle);
            assert_eq!(row.status, Status::Ok);
            actual.push((
                row.kind_name().map_err(Error::ScanStatus)?.to_owned(),
                row.start,
                row.end,
                row.token,
                row.text(source).map_err(Error::ScanStatus)?.to_owned(),
            ));
            for next in [row.next_sibling, row.first_child] {
                if next.index != u32::MAX {
                    pending.push(next);
                }
            }
        }
        let reference = expected
            .descendants_with_tokens()
            .map(|item| {
                let range = item.text_range();
                (
                    format!("{:?}", item.kind()),
                    u32::from(range.start()),
                    u32::from(range.end()),
                    u8::from(item.as_token().is_some()),
                    item.to_string(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, reference);
        Ok(())
    })
}

#[test]
fn invalid_foreign_and_expired_handles() -> Result<(), Error> {
    let tree = root("fn f() {}");
    let old = with_tree(&tree, Ok)?;
    assert_eq!((old.query)(old.root).status, Status::Expired);
    let result = with_tree(&tree, |current| {
        assert_eq!((current.query)(old.root).status, Status::Invalid);
        assert_eq!(
            (current.query)(NodeHandle {
                index: 999,
                ..current.root
            })
            .status,
            Status::Invalid
        );
        assert_eq!((current.query)(current.root).status, Status::Ok);
        Ok(())
    });
    assert!(matches!(result, Err(Error::ScanStatus(Status::Invalid))));
    Ok(())
}

#[test]
fn limits_unique_queries_even_when_plugin_ignores_failure() {
    let tree = root(&"fn f() {} ".repeat(100));
    let result = with_tree(&tree, |access| {
        let mut pending = vec![access.root];
        let mut visited = 0usize;
        while let Some(handle) = pending.pop() {
            let row = (access.query)(handle);
            if visited == 128 {
                assert_eq!(row.status, Status::Limit);
                return Ok(());
            }
            assert_eq!(row.status, Status::Ok);
            assert_eq!((access.query)(handle).status, Status::Ok);
            visited = visited.saturating_add(1);
            for next in [row.next_sibling, row.first_child] {
                if next.index != u32::MAX {
                    pending.push(next);
                }
            }
        }
        assert_eq!(visited, 128);
        Ok(())
    });
    assert!(matches!(result, Err(Error::ScanStatus(Status::Limit))));
}

#[test]
fn every_parser_kind_has_a_wire_name() -> Result<(), Error> {
    for raw in 0..u16::from(SyntaxKind::__LAST) {
        let kind = SyntaxKind::from(raw);
        if matches!(
            kind,
            SyntaxKind::TOMBSTONE | SyntaxKind::EOF | SyntaxKind::ERROR
        ) {
            continue;
        }
        let name = format!("{kind:?}");
        let end = NodeHandle {
            request: 0,
            index: u32::MAX,
        };
        let mut row = SyntaxRow {
            status: Status::Ok,
            kind: [0; 64],
            start: 0,
            end: 0,
            token: 0,
            first_child: end,
            next_sibling: end,
        };
        row.kind
            .get_mut(..name.len())
            .ok_or(Error::Limit)?
            .copy_from_slice(name.as_bytes());
        assert_eq!(row.kind_name().map_err(Error::ScanStatus)?, name);
    }
    Ok(())
}

fn node_of(access: SyntaxAccess, kind: &str) -> Result<NodeHandle, Error> {
    let mut pending = vec![access.root];
    while let Some(handle) = pending.pop() {
        let row = (access.query)(handle);
        if row.kind_name().map_err(Error::ScanStatus)? == kind {
            return Ok(handle);
        }
        for next in [row.next_sibling, row.first_child] {
            if next.index != u32::MAX {
                pending.push(next);
            }
        }
    }
    Err(Error::ScanStatus(Status::Invalid))
}

#[test]
fn semantic_plan_deduplicates_and_expires_handles() -> Result<(), Error> {
    use whippy_evidence::Want;
    use whippy_lint_api::semantic::Query;
    let tree = root("fn f() { value.trim(); }");
    let mut saved = None;
    let asks = plan(&tree, |access| {
        let receiver = node_of(access.syntax, "PATH_EXPR")?;
        let method = node_of(access.syntax, "METHOD_CALL_EXPR")?;
        for _ in 0..2 {
            assert_eq!((access.ask)(receiver, Query::Type), Status::Ok);
            assert_eq!((access.ask)(method, Query::Definition), Status::Ok);
        }
        saved = Some((access, receiver));
        Ok(())
    })?;
    assert_eq!(asks.len(), 2);
    assert!(
        asks.iter()
            .any(|q| q.want == Want::Type && q.span.start == 9 && q.span.end == 14)
    );
    assert!(
        asks.iter()
            .any(|q| q.want == Want::Definition && q.span.start == 9 && q.span.end == 21)
    );
    let (old, receiver) = saved.ok_or(Error::Descriptor)?;
    assert_eq!((old.ask)(receiver, Query::Type), Status::Expired);
    let stale = plan(&tree, |access| {
        assert_eq!((access.ask)(receiver, Query::Type), Status::Invalid);
        Ok(())
    });
    assert!(matches!(stale, Err(Error::ScanStatus(Status::Invalid))));
    Ok(())
}

#[test]
fn semantic_plan_rejects_unsupported_macro_input_as_a_batch() {
    use whippy_lint_api::semantic::Query;
    let result = plan(
        &root("fn f() { value.trim(); opaque!(value); }"),
        |access| {
            let valid = node_of(access.syntax, "PATH_EXPR")?;
            assert_eq!((access.ask)(valid, Query::Type), Status::Ok);
            let opaque = node_of(access.syntax, "TOKEN_TREE")?;
            assert_eq!((access.ask)(opaque, Query::Type), Status::Unsupported);
            Ok(())
        },
    );
    assert!(matches!(
        result,
        Err(Error::ScanStatus(Status::Unsupported))
    ));
}
