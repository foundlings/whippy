//! Borrow a cached green tree for one synchronous plugin invocation.
//! Only the callback thread holds cursors. Handles carry no host pointers.
use std::cell::RefCell;
use std::collections::BTreeSet;
use ra_ap_syntax::{ast, AstNode};
use whippy_evidence::{Ask, Span, Want};
use whippy_lint_api::semantic::{PlanAccess, Query};
use std::sync::atomic::{AtomicU64, Ordering};

use ra_ap_syntax::{GreenNode, SyntaxElement, SyntaxKind, SyntaxNode};
use whippy_lint_api::{
    Status,
    syntax::{NodeHandle, SyntaxAccess, SyntaxRow},
};
use whippy_lint_host::Error;

const NODE_LIMIT: usize = 128;
static NEXT: AtomicU64 = AtomicU64::new(1);
thread_local! {
    static CURRENT: RefCell<Option<Cursor>> = const { RefCell::new(None) };
}

struct Entry {
    element: SyntaxElement,
    row: Option<SyntaxRow>,
}

struct Cursor {
    request: u64,
    entries: Vec<Entry>,
    queried: usize,
    failure: Option<Status>,
    asks: Option<BTreeSet<Ask>>,
}

impl Cursor {
    fn register(&mut self, element: Option<SyntaxElement>) -> Result<NodeHandle, Status> {
        let index = if let Some(element) = element {
            let index = u32::try_from(self.entries.len()).map_err(|_cause| Status::Limit)?;
            self.entries.push(Entry { element, row: None });
            index
        } else {
            u32::MAX
        };
        Ok(NodeHandle {
            request: self.request,
            index,
        })
    }

    fn get(&mut self, handle: NodeHandle) -> Result<SyntaxRow, Status> {
        if handle.request != self.request {
            return Err(Status::Invalid);
        }
        let index = usize::try_from(handle.index).map_err(|_cause| Status::Invalid)?;
        let entry = self.entries.get(index).ok_or(Status::Invalid)?;
        if let Some(row) = entry.row {
            return Ok(row);
        }
        if self.queried >= NODE_LIMIT {
            return Err(Status::Limit);
        }
        self.queried = self.queried.saturating_add(1);
        let element = &entry.element;
        if element.kind() == SyntaxKind::ERROR {
            return Err(Status::Unsupported);
        }
        let name = format!("{:?}", element.kind());
        let mut kind = [0; 64];
        kind.get_mut(..name.len())
            .ok_or(Status::Unsupported)?
            .copy_from_slice(name.as_bytes());
        let range = element.text_range();
        let token = u8::from(element.as_token().is_some());
        let first = element.as_node().and_then(SyntaxNode::first_child_or_token);
        let sibling = element.next_sibling_or_token();
        let row = SyntaxRow {
            status: Status::Ok,
            kind,
            token,
            start: range.start().into(),
            end: range.end().into(),
            first_child: self.register(first)?,
            next_sibling: self.register(sibling)?,
        };
        self.entries.get_mut(index).ok_or(Status::Invalid)?.row = Some(row);
        Ok(row)
    }
}

extern "C" fn query(handle: NodeHandle) -> SyntaxRow {
    let result = CURRENT.with(|slot| {
        let mut slot = slot.try_borrow_mut().map_err(|_cause| Status::Busy)?;
        let cursor = slot.as_mut().ok_or(Status::Expired)?;
        let result = cursor.get(handle);
        if let Err(status) = result {
            cursor.failure.get_or_insert(status);
        }
        result
    });
    match result {
        Ok(row) => row,
        Err(status) => {
            let end = NodeHandle {
                request: handle.request,
                index: u32::MAX,
            };
            SyntaxRow {
                status,
                kind: [0; 64],
                start: 0,
                end: 0,
                token: 0,
                first_child: end,
                next_sibling: end,
            }
        },
    }
}

impl Cursor {
    fn request_fact(&mut self, handle: NodeHandle, query: Query) -> Result<(), Status> {
        let row = self.get(handle)?;
        let index = usize::try_from(handle.index).map_err(|_| Status::Invalid)?;
        let kind = self
            .entries
            .get(index)
            .ok_or(Status::Invalid)?
            .element
            .kind();
        if !ast::Expr::can_cast(kind) || kind == SyntaxKind::MACRO_EXPR {
            return Err(Status::Unsupported);
        }
        let want = match query {
            Query::Type => Want::Type,
            Query::Definition => Want::Definition,
        };
        self.asks.as_mut().ok_or(Status::Expired)?.insert(Ask {
            span: Span {
                start: row.start,
                end: row.end,
            },
            want,
        });
        Ok(())
    }
}

extern "C" fn ask(handle: NodeHandle, query: Query) -> Status {
    CURRENT.with(|slot| {
        let Ok(mut slot) = slot.try_borrow_mut() else {
            return Status::Busy;
        };
        let Some(cursor) = slot.as_mut() else {
            return Status::Expired;
        };
        match cursor.request_fact(handle, query) {
            Ok(()) => Status::Ok,
            Err(status) => {
                cursor.failure.get_or_insert(status);
                status
            },
        }
    })
}

pub(super) fn plan(
    tree: &GreenNode,
    collect: impl FnOnce(PlanAccess) -> Result<(), Error>,
) -> Result<Vec<Ask>, Error> {
    with_tree(tree, |syntax| {
        CURRENT.with(|slot| {
            slot.borrow_mut()
                .as_mut()
                .ok_or(Error::ScanStatus(Status::Expired))?
                .asks = Some(BTreeSet::new());
            Ok::<_, Error>(())
        })?;
        collect(PlanAccess { syntax, ask })?;
        CURRENT.with(|slot| {
            let asks = slot
                .borrow_mut()
                .as_mut()
                .and_then(|cursor| cursor.asks.take())
                .ok_or(Error::ScanStatus(Status::Expired))?;
            Ok(asks.into_iter().collect())
        })
    })
}

struct Active;

impl Drop for Active {
    fn drop(&mut self) {
        CURRENT.with(|slot| drop(slot.take()));
    }
}

pub(super) fn with_tree<T>(
    tree: &GreenNode,
    scan: impl FnOnce(SyntaxAccess) -> Result<T, Error>,
) -> Result<T, Error> {
    let request = NEXT
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
            value.checked_add(1)
        })
        .map_err(|_cause| Error::Limit)?;
    let mut cursor = Cursor {
        request,
        entries: Vec::new(),
        queried: 0,
        failure: None,
        asks: None,
    };
    let root = cursor
        .register(Some(SyntaxNode::new_root(tree.clone()).into()))
        .map_err(Error::ScanStatus)?;
    CURRENT.with(|slot| {
        if slot.borrow().is_some() {
            return Err(Error::ScanStatus(Status::Busy));
        }
        slot.replace(Some(cursor));
        Ok(())
    })?;
    let _active = Active;
    let value = scan(SyntaxAccess { root, query })?;
    if let Some(failure) =
        CURRENT.with(|slot| slot.borrow().as_ref().and_then(|cursor| cursor.failure))
    {
        return Err(Error::ScanStatus(failure));
    }
    Ok(value)
}

#[cfg(test)]
mod tests;
