use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::disallowed_names",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Placeholder {
    Foo,
    Baz,
    Quux,
}

impl Placeholder {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "foo" => Some(Self::Foo),
            "baz" => Some(Self::Baz),
            "quux" => Some(Self::Quux),
            _ => None,
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::Foo => "use of a disallowed/placeholder name `foo`",
            Self::Baz => "use of a disallowed/placeholder name `baz`",
            Self::Quux => "use of a disallowed/placeholder name `quux`",
        }
    }
}

#[derive(Default)]
pub struct Names {
    candidates: Vec<(Placeholder, TextRange)>,
    ambiguous: Vec<(Placeholder, TextRange)>,
}

impl Names {
    pub fn observe(&mut self, node: &SyntaxNode) {
        let scope = || enclosing_scope(node);
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only binding patterns and declarations can affect placeholder names"
        )]
        match node.kind() {
            SyntaxKind::IDENT_PAT => {
                if let Some(name) =
                    ast::IdentPat::cast(node.clone()).and_then(|binding| binding.name())
                    && let Some(placeholder) = Placeholder::parse(name.text())
                {
                    self.candidates
                        .push((placeholder, name.syntax().text_range()));
                }
            },
            SyntaxKind::CONST => {
                if let Some(name) =
                    ast::Const::cast(node.clone()).and_then(|constant| constant.name())
                {
                    self.mark(name.text(), scope);
                }
            },
            SyntaxKind::STRUCT => {
                if let Some(unit) = ast::Struct::cast(node.clone())
                    && unit.field_list().is_none()
                    && let Some(name) = unit.name()
                {
                    self.mark(name.text(), scope);
                }
            },
            SyntaxKind::CONST_PARAM => {
                if let Some(name) =
                    ast::ConstParam::cast(node.clone()).and_then(|parameter| parameter.name())
                {
                    self.mark(name.text(), || {
                        node.parent()
                            .and_then(|list| list.parent())
                            .map(|owner| owner.text_range())
                    });
                }
            },
            SyntaxKind::USE_TREE => {
                if let Some(import) = ast::UseTree::cast(node.clone()) {
                    self.import(&import, scope);
                }
            },
            _ => {},
        }
    }

    fn import(&mut self, import: &ast::UseTree, scope: impl FnOnce() -> Option<TextRange>) {
        if let Some(name) = import.rename().and_then(|rename| rename.name()) {
            self.mark(name.text(), scope);
        } else if import.use_tree_list().is_none()
            && import.star_token().is_none()
            && let Some(name) = import
                .path()
                .and_then(|path| path.segment())
                .and_then(|segment| segment.name_ref())
        {
            self.mark(name.text(), scope);
        }
    }

    fn mark(&mut self, text: &str, scope: impl FnOnce() -> Option<TextRange>) {
        if let Some(name) = Placeholder::parse(text.strip_prefix("r#").unwrap_or(text))
            && let Some(range) = scope()
        {
            self.ambiguous.push((name, range));
        }
    }

    pub fn finish(self, test_scopes: &[TextRange], candidates: &mut Vec<Candidate>) {
        candidates.extend(self.candidates.into_iter().filter_map(|(name, range)| {
            let test = test_scopes
                .get(test_scopes.partition_point(|scope| scope.end() <= range.start()))
                .is_some_and(|scope| scope.contains_range(range));
            let ambiguous = self
                .ambiguous
                .iter()
                .any(|(other, scope)| *other == name && scope.contains_range(range));
            (!test && !ambiguous).then_some(Candidate {
                lint: &LINT,
                range,
                message: name.message(),
            })
        }));
    }
}

fn enclosing_scope(node: &SyntaxNode) -> Option<TextRange> {
    node.ancestors()
        .skip(1)
        .find(|ancestor| {
            ast::StmtList::can_cast(ancestor.kind())
                || ast::ItemList::can_cast(ancestor.kind())
                || ast::SourceFile::can_cast(ancestor.kind())
        })
        .map(|ancestor| ancestor.text_range())
}

#[cfg(test)]
#[path = "tests/disallowed_names.rs"]
mod tests;
