//! Empty implementations of the standard `Drop` trait.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, StandardTrait, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::empty_drop",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    trait_path: TextRange,
    edit_range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let implementation = ast::Impl::cast(node.clone())?;
        let trait_type = implementation.trait_()?;
        let ast::Type::PathType(path_type) = trait_type else {
            return None;
        };
        let path = path_type.path()?;
        if path.segment()?.name_ref()?.text() != "Drop" {
            return None;
        }
        let mut items = implementation.assoc_item_list()?.assoc_items();
        let ast::AssocItem::Fn(method) = items.next()? else {
            return None;
        };
        if items.next().is_some() || method.name()?.text() != "drop" {
            return None;
        }
        let mut statements = method.body()?.stmt_list()?;
        loop {
            if statements.statements().next().is_some() {
                return None;
            }
            let Some(tail) = statements.tail_expr() else {
                break;
            };
            let ast::Expr::BlockExpr(block) = tail else {
                return None;
            };
            statements = block.stmt_list()?;
        }
        let range = crate::code_range(implementation.syntax());
        let mut end = implementation.syntax().text_range().end();
        if let Some(ra_ap_syntax::NodeOrToken::Token(token)) =
            implementation.syntax().next_sibling_or_token()
            && token.kind() == ra_ap_syntax::SyntaxKind::WHITESPACE
        {
            let text = token.text();
            let newline_end = text.find('\n').map(|offset| offset + 1);
            if let Some(offset) = newline_end {
                end = token.text_range().start() + ra_ap_syntax::TextSize::from(offset as u32);
            }
        }
        Some(Self {
            range,
            trait_path: path.syntax().text_range(),
            edit_range: TextRange::new(range.start(), end),
        })
    }

    #[must_use]
    pub fn question(&self) -> whippy_evidence::Ask {
        crate::ask(self.trait_path, Want::StandardTrait(StandardTrait::Drop))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(
                self.question().span,
                Want::StandardTrait(StandardTrait::Drop),
            )
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "empty drop implementation",
            })
    }

    #[must_use]
    pub fn edit(&self) -> crate::SourceEdit {
        crate::SourceEdit {
            range: self.edit_range,
            replacement: String::new(),
        }
    }
}
