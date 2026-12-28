use crate::doc_markup::{Markup, Role, roles};
use crate::documentation::Document;
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasAttrs},
};

#[derive(Clone, Copy)]
pub enum Safety {
    Safe,
    Unsafe,
}

#[derive(Clone, Copy)]
pub enum Subject {
    Function(Safety),
    Trait(Safety),
    Field(Safety),
}

#[derive(Default)]
pub struct Headings {
    pub safety: bool,
    pub errors: bool,
    pub panics: bool,
}

impl Headings {
    /// Read ordinary ATX and Setext headings from the existing Markdown block scan.
    #[must_use]
    pub fn lower(document: &Document, markup: &Markup<'_>) -> Self {
        if document.has_decoded_literals() {
            let lines: Vec<_> = document.decoded_lines().collect();
            Self::scan(lines.iter().copied().zip(roles(lines.iter().copied())))
        } else {
            Self::scan(
                markup
                    .lines
                    .iter()
                    .map(|line| line.text)
                    .zip(markup.roles.iter().copied()),
            )
        }
    }

    fn scan<'a>(lines: impl Iterator<Item = (&'a str, Role<'a>)>) -> Self {
        let mut headings = Self::default();
        let mut previous = None;
        for (line, role) in lines {
            if role != Role::Prose {
                previous = None;
                continue;
            }
            let text = line.trim();
            if let Some(title) = atx(text) {
                headings.observe(title);
                previous = None;
            } else if setext(text) {
                if let Some(title) = previous.take() {
                    headings.observe(title);
                }
            } else {
                previous = (!text.is_empty()).then_some(text);
            }
        }
        headings
    }

    fn observe(&mut self, title: &str) {
        let text = ["**", "__", "*", "_"]
            .into_iter()
            .find_map(|marker| title.strip_prefix(marker)?.strip_suffix(marker))
            .unwrap_or(title)
            .trim();
        self.safety |= matches!(
            text,
            "Safety" | "SAFETY" | "Implementation safety" | "Implementation Safety"
        );
        self.errors |= text == "Errors";
        self.panics |= text == "Panics";
    }
}

fn atx(text: &str) -> Option<&str> {
    let title = text.trim_start_matches('#');
    let marks = text.len().checked_sub(title.len())?;
    if !(1..=6).contains(&marks) || !title.starts_with([' ', '\t']) {
        return None;
    }
    let title = title.trim();
    let without_closing = title.trim_end_matches('#');
    Some(if without_closing.ends_with([' ', '\t']) {
        without_closing.trim_end()
    } else {
        title
    })
}

fn setext(text: &str) -> bool {
    text.as_bytes().first().is_some_and(|marker| {
        matches!(marker, b'=' | b'-') && text.bytes().all(|byte| byte == *marker)
    })
}

#[derive(Clone, Copy)]
pub struct SafetyContract {
    pub range: TextRange,
    pub section: bool,
    pub subject: Subject,
}

impl SafetyContract {
    #[must_use]
    pub fn new(node: &SyntaxNode, headings: &Headings, subject: Subject) -> Option<Self> {
        Some(Self {
            range: crate::item_span(node)?,
            section: headings.safety,
            subject,
        })
    }
}

#[must_use]
pub fn has_hidden_docs(node: &SyntaxNode) -> bool {
    ast::AnyHasAttrs::cast(node.clone()).is_some_and(|owner| {
        owner.attrs().any(|attr| {
            attr.simple_name().as_deref() == Some("doc")
                && matches!(attr.meta(), Some(ast::Meta::TokenTreeMeta(meta)) if crate::documentation::hidden(&meta))
        })
    })
}

/// Conditional documentation can change which section belongs to this owner.
#[must_use]
pub fn has_conditional_docs(node: &SyntaxNode) -> bool {
    ast::AnyHasAttrs::cast(node.clone()).is_some_and(|owner| {
        owner.attrs().any(
            |attr| matches!(attr.meta(), Some(ast::Meta::CfgAttrMeta(cfg)) if conditional_doc(&cfg)),
        )
    })
}

fn conditional_doc(cfg: &ast::CfgAttrMeta) -> bool {
    cfg.metas().any(|meta| {
        meta.simple_name().as_deref() == Some("doc")
            || matches!(meta, ast::Meta::CfgAttrMeta(inner) if conditional_doc(&inner))
    })
}
