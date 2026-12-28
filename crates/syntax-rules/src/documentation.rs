//! Source-mapped fragments of written documentation, grouped by lint owner.

use ra_ap_syntax::{AstNode, AstToken, SyntaxKind, SyntaxNode, TextRange, TextSize, ast};
use ast::IsString;

pub struct Document {
    fragments: Vec<Fragment>,
}

struct Fragment {
    text: String,
    source: TextRange,
    contents: TextSize,
    form: Form,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Form {
    Line,
    Block {
        indent: usize,
        decorated: bool,
    },
    Literal {
        empty: bool,
        spelling: LiteralSpelling,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LiteralSpelling {
    Plain,
    Raw,
    CookedWithEscapes,
}

#[derive(Clone, Copy)]
pub(crate) struct Line<'a> {
    pub text: &'a str,
    pub start: TextSize,
    pub form: Form,
    pub fragment: TextRange,
}

impl Line<'_> {
    pub fn range(self, offset: usize, length: usize) -> Option<TextRange> {
        let prefix = self.text.get(..offset)?;
        let span = self.text.get(offset..offset.checked_add(length)?)?;
        Some(TextRange::at(
            self.start.checked_add(TextSize::of(prefix))?,
            TextSize::of(span),
        ))
    }
}

impl Document {
    #[must_use]
    pub fn lower(owner: &SyntaxNode) -> Option<Self> {
        if !ast::AnyHasAttrs::can_cast(owner.kind()) {
            return None;
        }
        // Inner documentation in an item's list belongs to that item.
        if matches!(
            owner.kind(),
            SyntaxKind::ITEM_LIST
                | SyntaxKind::STMT_LIST
                | SyntaxKind::ASSOC_ITEM_LIST
                | SyntaxKind::EXTERN_ITEM_LIST
        ) && owner
            .ancestors()
            .skip(1)
            .take(2)
            .any(|parent| ast::Item::can_cast(parent.kind()))
        {
            return None;
        }
        let mut document = Self {
            fragments: Vec::new(),
        };
        document.extend(owner, false)?;
        if ast::Item::can_cast(owner.kind()) {
            for list in owner.children().filter_map(|child| {
                if child.kind() == SyntaxKind::BLOCK_EXPR {
                    child
                        .children()
                        .find(|node| node.kind() == SyntaxKind::STMT_LIST)
                } else {
                    matches!(
                        child.kind(),
                        SyntaxKind::ITEM_LIST
                            | SyntaxKind::ASSOC_ITEM_LIST
                            | SyntaxKind::EXTERN_ITEM_LIST
                    )
                    .then_some(child)
                }
            }) {
                document.extend(&list, true)?;
            }
        }
        (!document.fragments.is_empty()).then_some(document)
    }

    fn extend(&mut self, owner: &SyntaxNode, inner_only: bool) -> Option<()> {
        for node in owner.children() {
            if node.kind() == SyntaxKind::DOC_COMMENT {
                if let Some(comment) = ast::DocComment::cast(node)
                    .filter(|doc| !inner_only || doc.kind() == ast::AttrKind::Inner)
                {
                    let source = comment.syntax().text_range();
                    let text = comment.text();
                    self.fragments.push(Fragment {
                        text: text.to_owned(),
                        source,
                        contents: source.start().checked_add(ast::DocComment::PREFIX_LEN)?,
                        form: if comment.shape().is_line() {
                            Form::Line
                        } else {
                            block_form(text)
                        },
                    });
                }
            } else if node.kind() == SyntaxKind::ATTR {
                let Some(attr) = ast::Attr::cast(node)
                    .filter(|attr| !inner_only || attr.kind() == ast::AttrKind::Inner)
                else {
                    continue;
                };
                let Some(meta) = attr.meta() else {
                    continue;
                };
                if meta.simple_name().as_deref() != Some("doc") {
                    continue;
                }
                if let ast::Meta::TokenTreeMeta(list) = &meta
                    && hidden(list)
                {
                    return None;
                }
                if let ast::Meta::KeyValueMeta(value) = meta {
                    self.fragments.push(literal(&value)?);
                }
            }
        }
        Some(())
    }

    pub(crate) fn lines(&self) -> impl Iterator<Item = Line<'_>> {
        self.fragments.iter().flat_map(|fragment| {
            fragment
                .text
                .split_inclusive('\n')
                .chain(fragment.text.is_empty().then_some(""))
                .enumerate()
                .scan(fragment.contents, move |position, (index, chunk)| {
                    let start = *position;
                    *position = position.checked_add(TextSize::of(chunk))?;
                    let raw = chunk.trim_end_matches(['\r', '\n']);
                    let text = line_text(raw, index, fragment.form);
                    let indent = TextSize::of(raw).checked_sub(TextSize::of(text))?;
                    Some(Line {
                        text,
                        start: start.checked_add(indent)?,
                        form: fragment.form,
                        fragment: fragment.source,
                    })
                })
        })
    }

    pub(crate) fn empty(&self) -> Option<TextRange> {
        if !self.fragments.iter().all(|fragment| match fragment.form {
            Form::Literal { empty, .. } => empty,
            Form::Line => fragment.text.trim().is_empty(),
            Form::Block { .. } => fragment
                .text
                .lines()
                .enumerate()
                .all(|(index, line)| line_text(line, index, fragment.form).trim().is_empty()),
        }) {
            return None;
        }
        Some(TextRange::new(
            self.fragments.first()?.source.start(),
            self.fragments.last()?.source.end(),
        ))
    }
}

fn hidden(meta: &ast::TokenTreeMeta) -> bool {
    meta.token_tree().is_some_and(|tree| {
        tree.syntax()
            .children_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .any(|token| token.text() == "hidden")
    })
}

fn block_form(text: &str) -> Form {
    let mut continuation = text.lines().skip(1).filter(|line| !line.trim().is_empty());
    let Some(first) = continuation.next() else {
        return Form::Block {
            indent: 0,
            decorated: false,
        };
    };
    let mut indent = first.bytes().take_while(|byte| *byte == b' ').count();
    let mut decorated = first.trim_start().starts_with('*');
    for line in continuation {
        indent = indent.min(line.bytes().take_while(|byte| *byte == b' ').count());
        decorated &= line.trim_start().starts_with('*');
    }
    Form::Block { indent, decorated }
}

fn line_text(raw: &str, index: usize, form: Form) -> &str {
    match form {
        Form::Block { indent, decorated } if index != 0 => {
            let text = raw.get(indent..).unwrap_or(raw);
            if decorated {
                text.trim_start()
                    .strip_prefix('*')
                    .map_or(text, |rest| rest.strip_prefix(' ').unwrap_or(rest))
            } else {
                text
            }
        },
        Form::Line | Form::Literal { .. } | Form::Block { .. } => {
            raw.strip_prefix(' ').unwrap_or(raw)
        },
    }
}

fn literal(value: &ast::KeyValueMeta) -> Option<Fragment> {
    let ast::Expr::Literal(expr) = value.expr()? else {
        return None;
    };
    let ast::LiteralKind::String(string) = expr.kind() else {
        return None;
    };
    let empty = match string.value() {
        Ok(decoded) => decoded.trim().is_empty(),
        // An invalid literal has no reliable documentation text.
        Err(_) => return None,
    };
    let raw = string.text_without_quotes();
    Some(Fragment {
        // Retain the part of a cooked literal before its first escape, where source offsets agree.
        text: if string.is_raw() {
            raw
        } else {
            raw.split('\\').next()?
        }
        .to_owned(),
        source: string.syntax().text_range(),
        contents: string.text_range_between_quotes()?.start(),
        form: Form::Literal {
            empty,
            spelling: if string.is_raw() {
                LiteralSpelling::Raw
            } else if raw.contains('\\') {
                LiteralSpelling::CookedWithEscapes
            } else {
                LiteralSpelling::Plain
            },
        },
    })
}
