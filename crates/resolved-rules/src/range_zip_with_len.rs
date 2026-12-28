use ra_ap_syntax::ast::HasArgList as _;
use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::RangeItem};
use whippy_candidate::Candidate;
use whippy_evidence::{Definition, Facts, Origin, StandardItem, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::range_zip_with_len",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    zip: TextRange,
    iterator: TextRange,
    length: TextRange,
    collection: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let zip = ast::MethodCallExpr::cast(node.clone())?;
        if zip.name_ref()?.text() != "zip" || zip.arg_list()?.args().count() != 1 {
            return None;
        }
        let ast::Expr::MethodCallExpr(iterator) = zip.receiver()? else {
            return None;
        };
        if iterator.name_ref()?.text() != "iter" || iterator.arg_list()?.args().next().is_some() {
            return None;
        }
        let collection = iterator.receiver()?;
        let ast::Expr::RangeExpr(range) = zip.arg_list()?.args().next()? else {
            return None;
        };
        if range.op_kind()? != ast::RangeOp::Exclusive
            || range.start()?.syntax().text().to_string() != "0"
        {
            return None;
        }
        let ast::Expr::MethodCallExpr(length) = range.end()? else {
            return None;
        };
        if length.name_ref()?.text() != "len"
            || length.arg_list()?.args().next().is_some()
            || length.receiver()?.syntax().text().to_string()
                != collection.syntax().text().to_string()
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            zip: node.text_range(),
            iterator: iterator.syntax().text_range(),
            length: length.syntax().text_range(),
            collection: collection.syntax().text_range(),
        })
    }

    pub fn asks(&self, asks: &mut Vec<whippy_evidence::Ask>) {
        asks.extend([
            ask(self.zip, Want::StandardItem(StandardItem::IteratorMethod)),
            ask(self.iterator, Want::Type),
            ask(self.length, Want::Definition),
            ask(self.collection, Want::Type),
        ]);
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let is_zip = facts.holds(
            crate::span(self.zip),
            Want::StandardItem(StandardItem::IteratorMethod),
        );
        let is_len = matches!(facts.definition(crate::span(self.length)), Some(Definition::Method { owner: whippy_evidence::Owner::Inherent { origin: Origin::Builtin, .. }, name }) if name == "len");
        let is_slice_iterator = matches!(facts.type_of(crate::span(self.iterator)), Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "slice::iter::Iter");
        let is_standard_collection = matches!(facts.type_of(crate::span(self.collection)), Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "vec::Vec");
        (is_zip && is_len && is_slice_iterator && is_standard_collection).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "using `.zip()` with a range and `.len()`",
        })
    }
}

#[cfg(test)]
#[path = "tests/range_zip_with_len.rs"]
mod tests;
