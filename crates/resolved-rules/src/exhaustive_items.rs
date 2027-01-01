use crate::code_range;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::Lint;

#[derive(Clone)]
pub struct Site {
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    indent: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode, lint: &'static Lint<'static>) -> Option<Self> {
        let is_enum = ast::Enum::can_cast(node.kind());
        let is_struct = ast::Struct::can_cast(node.kind());
        if !is_enum && !is_struct {
            return None;
        }
        let attrs = if is_enum {
            ast::Enum::cast(node.clone())?.attrs().collect::<Vec<_>>()
        } else {
            ast::Struct::cast(node.clone())?.attrs().collect::<Vec<_>>()
        };
        if attrs.iter().any(|attribute| {
            let text = attribute.syntax().text().to_string();
            text.contains("non_exhaustive") || conditional_attribute(&text)
        }) {
            return None;
        }
        if is_struct {
            let structure = ast::Struct::cast(node.clone())?;
            if structure.field_list().is_some_and(|list| list.fields().any(|field| {
                field.visibility().is_none_or(|visibility| {
                    visibility.syntax().text().to_string() != "pub"
                }) || field.attrs().any(|attribute| {
                    let text = attribute.syntax().text().to_string();
                    conditional_attribute(&text) || text.contains("default")
                })
            })) {
                return None;
            }
        }
        let start = usize::from(code_range(node).start());
        let source = node.ancestors().last()?.text().to_string();
        let prefix = source.get(..start)?;
        let line_start = prefix.rfind('\n').map_or(0, |index| index + 1);
        let indent = prefix.get(line_start..)?.to_owned();
        Some(Self {
            range: code_range(node),
            lint,
            indent,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::ExportedAdt)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts.holds(self.question().span, Want::ExportedAdt).then_some(Candidate {
            lint: self.lint,
            range: self.range,
            message: "exported type should be marked #[non_exhaustive]",
        })
    }

    #[must_use]
    pub fn edit(&self) -> crate::SourceEdit {
        crate::SourceEdit {
            range: TextRange::empty(self.range.start()),
            replacement: format!("#[non_exhaustive]\n{}", self.indent),
        }
    }
}

fn conditional_attribute(text: &str) -> bool {
    let path = text
        .trim_start_matches('#')
        .trim_start_matches('[')
        .split(['(', ']'])
        .next()
        .unwrap_or_default()
        .trim();
    matches!(path, "cfg" | "cfg_attr")
}
