//! Blank lines within the leading attribute and comment list of an item.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, TextSize, ast};

#[derive(Clone, Copy)]
pub(crate) enum Attachment {
    Attribute,
    Documentation,
}

pub struct Gap {
    pub(crate) kind: Attachment,
    pub(crate) range: TextRange,
    pub(crate) blank_lines: usize,
}

impl Gap {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::Item::can_cast(node.kind()) {
            return None;
        }
        let mut previous = None;
        let mut gap: Option<Self> = None;
        for part in node.children_with_tokens() {
            let range = part.text_range();
            let kind = part.kind();
            if matches!(kind, SyntaxKind::ATTR | SyntaxKind::DOC_COMMENT) {
                previous = attachment(part.into_node()?).map(|kind| (kind, range.start()));
            } else if kind == SyntaxKind::WHITESPACE {
                let (Some((kind, start)), Some(space)) = (previous, part.as_token()) else {
                    continue;
                };
                let Some((last, blank_lines)) = empty_lines(space.text()) else {
                    continue;
                };
                let end = range.start().checked_add(last)?;
                if let Some(existing) = &mut gap {
                    existing.range = TextRange::new(existing.range.start(), end);
                    existing.blank_lines = existing.blank_lines.checked_add(blank_lines)?;
                } else {
                    gap = Some(Self {
                        kind,
                        range: TextRange::new(start, end),
                        blank_lines,
                    });
                }
            } else if kind != SyntaxKind::COMMENT {
                break;
            }
        }
        gap
    }
}

fn empty_lines(space: &str) -> Option<(TextSize, usize)> {
    let mut newlines = space.match_indices('\n').skip(1);
    let (first, _) = newlines.next()?;
    let (last, count) = newlines.try_fold((first, 1_usize), |(_, count), (offset, _)| {
        Some((offset, count.checked_add(1)?))
    })?;
    Some((TextSize::of(space.get(..last)?), count))
}

fn attachment(node: SyntaxNode) -> Option<Attachment> {
    if let Some(attribute) = ast::Attr::cast(node.clone()) {
        return (!attribute.kind().is_inner()
            && attribute.simple_name().as_deref() != Some("derive")
            && !matches!(attribute.meta(), Some(ast::Meta::CfgAttrMeta(_))))
        .then_some(Attachment::Attribute);
    }
    let docs = ast::DocComment::cast(node)?;
    (!docs.kind().is_inner()).then_some(Attachment::Documentation)
}
