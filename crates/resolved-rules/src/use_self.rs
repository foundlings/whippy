//! Match written patterns and signature types to their enclosing impl receiver.
use crate::{
    ask,
    type_names::TypeNames,
    written_msrv::{self, Msrv},
};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::use_self",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

enum SiteKind {
    Pattern,
    SignatureType,
    TraitDeclaration,
    Expression,
    RecursiveType,
}

pub struct Site {
    pub range: TextRange,
    written: Msrv,
    kind: SiteKind,
}

fn inside_impl(node: &SyntaxNode) -> bool {
    for owner in node.ancestors().skip(1) {
        if ast::Impl::can_cast(owner.kind()) {
            return true;
        }
        if ast::Item::can_cast(owner.kind())
            && !owner
                .parent()
                .is_some_and(|parent| ast::AssocItemList::can_cast(parent.kind()))
        {
            return false;
        }
    }
    false
}

impl Site {
    #[must_use]
    pub fn lower_signature(node: &SyntaxNode, names: &TypeNames) -> Option<Self> {
        let path = ast::PathType::cast(node.clone())?.path()?;
        let name = path.segment()?.name_ref()?;
        if name.text() == "Self" {
            return None;
        }
        let mut signature_part = node.kind();
        for ancestor in node.ancestors().skip(1) {
            if let Some(function) = ast::Fn::cast(ancestor.clone()) {
                if !matches!(
                    signature_part,
                    ra_ap_syntax::SyntaxKind::PARAM_LIST | ra_ap_syntax::SyntaxKind::RET_TYPE
                ) {
                    return None;
                }
                let items = ast::AssocItemList::cast(function.syntax().parent()?)?;
                let owner = ast::Impl::cast(items.syntax().parent()?)?;
                if owner.trait_().is_none()
                    && path.qualifier().is_none()
                    && matches!(
                        name.text(),
                        "u8" | "u16"
                            | "u32"
                            | "u64"
                            | "u128"
                            | "usize"
                            | "i8"
                            | "i16"
                            | "i32"
                            | "i64"
                            | "i128"
                            | "isize"
                            | "bool"
                            | "char"
                            | "str"
                            | "f32"
                            | "f64"
                    )
                    && !names.may_be_alias(name.text())
                    && owner.self_ty()?.syntax().text() != name.text()
                {
                    return None;
                }
                return Some(Self {
                    range: node.text_range(),
                    written: written_msrv::inherited(node)?,
                    kind: if owner.trait_().is_some() {
                        SiteKind::TraitDeclaration
                    } else {
                        SiteKind::SignatureType
                    },
                });
            }
            if let Some(alias) = ast::TypeAlias::cast(ancestor.clone()) {
                let items = ast::AssocItemList::cast(alias.syntax().parent()?)?;
                let owner = ast::Impl::cast(items.syntax().parent()?)?;
                return (owner.trait_().is_some()
                    && alias
                        .ty()?
                        .syntax()
                        .text_range()
                        .contains_range(node.text_range()))
                .then_some(Self {
                    range: node.text_range(),
                    written: written_msrv::inherited(node)?,
                    kind: SiteKind::TraitDeclaration,
                });
            }
            if ast::Item::can_cast(ancestor.kind()) {
                return None;
            }
            signature_part = ancestor.kind();
        }
        None
    }

    #[must_use]
    pub fn lower_recursive(node: &SyntaxNode) -> Option<Self> {
        let path = ast::PathType::cast(node.clone())?.path()?;
        let name = path.segment()?.name_ref()?;
        if name.text() == "Self" {
            return None;
        }
        let field = node.ancestors().find(|owner| {
            ast::RecordField::can_cast(owner.kind())
                || ast::TupleField::can_cast(owner.kind())
                || ast::Item::can_cast(owner.kind())
        })?;
        if !ast::RecordField::can_cast(field.kind()) && !ast::TupleField::can_cast(field.kind()) {
            return None;
        }
        let owner = field.ancestors().find_map(ast::Item::cast)?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only owners with a written self type provide a replacement"
        )]
        let enclosing = match owner {
            ast::Item::Struct(owner) => owner.name()?,
            ast::Item::Enum(owner) => owner.name()?,
            _ => return None,
        };
        (enclosing.text() == name.text()).then_some(Self {
            range: node.text_range(),
            written: written_msrv::inherited(node)?,
            kind: SiteKind::RecursiveType,
        })
    }

    #[must_use]
    pub fn lower_expression(node: &SyntaxNode) -> Option<Self> {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Other expressions do not identify a type path"
        )]
        let path = match ast::Expr::cast(node.clone())? {
            ast::Expr::PathExpr(expression) => expression.path()?,
            ast::Expr::RecordExpr(expression) => expression.path()?,
            _ => return None,
        };
        let first = path.segments().next()?.name_ref()?;
        if first.text() == "Self"
            || (first.text() == "self" && path.qualifier().is_none())
            || !inside_impl(node)
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            written: written_msrv::inherited(node)?,
            kind: SiteKind::Expression,
        })
    }

    #[must_use]
    pub fn lower_pattern(node: &SyntaxNode) -> Option<Self> {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only patterns with a type path can use Self"
        )]
        match ast::Pat::cast(node.clone())? {
            ast::Pat::PathPat(path) => {
                path.path()?;
            },
            ast::Pat::TupleStructPat(tuple) => {
                tuple.path()?;
            },
            ast::Pat::RecordPat(record) => {
                record.path()?;
            },
            ast::Pat::IdentPat(ident) if ident.name()?.text().chars().next()?.is_uppercase() => {},
            _ => return None,
        }
        inside_impl(node).then_some(Self {
            range: node.text_range(),
            written: written_msrv::inherited(node)?,
            kind: SiteKind::Pattern,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        let want = match self.kind {
            SiteKind::Pattern => Want::UseSelfPattern,
            SiteKind::SignatureType => Want::UseSelfSignatureType,
            SiteKind::TraitDeclaration => Want::UseSelfTraitDeclaration,
            SiteKind::Expression => Want::UseSelfExpression,
            SiteKind::RecursiveType => Want::UseSelfRecursiveType,
        };
        ask(self.range, want)
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
        recursive_types: bool,
    ) -> Option<Candidate> {
        if matches!(self.kind, SiteKind::RecursiveType) && !recursive_types {
            return None;
        }
        let version = match self.written {
            Msrv::Explicit(major, minor) => Some((u64::from(major), u64::from(minor))),
            Msrv::Unspecified => match configured {
                Some(value) => {
                    let (major, minor) = written_msrv::parse(value)?;
                    Some((u64::from(major), u64::from(minor)))
                },
                None => manifest,
            },
        };
        if version.is_some_and(|version| version < (1, 37)) {
            return None;
        }
        let question = self.question();
        let Some(Answer::Spans(spans)) = facts.answer(question.span, question.want) else {
            return None;
        };
        let [span] = spans.as_slice() else {
            return None;
        };
        let range = TextRange::new(span.start.into(), span.end.into());
        self.range.contains_range(range).then_some(Candidate {
            lint: &LINT,
            range,
            message: "unnecessary structure name repetition",
        })
    }
}

#[cfg(test)]
#[path = "tests/use_self.rs"]
mod tests;
