use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::{Facts, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::await_holding_invalid_type",
    groups: &["clippy::suspicious", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    initializer: TextRange,
    name: TextRange,
    live_use_after_await: bool,
    shadowed: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        let pattern = statement.pat()?;
        let ast::Pat::IdentPat(binding) = pattern else {
            return None;
        };
        let name = binding.name()?.syntax().text_range();
        let initializer = statement.initializer()?;
        let function = node.ancestors().find_map(ast::Fn::cast)?;
        if function.async_token().is_none() {
            return None;
        }
        let body = function.body()?;
        let await_node = body
            .syntax()
            .descendants()
            .filter_map(ast::AwaitExpr::cast)
            .find(|await_expr| {
                await_expr.syntax().text_range().start() > node.text_range().end()
            })?;
        let spelling = binding.name()?;
        let name_text = spelling.text();
        let live_use_after_await = body
            .syntax()
            .descendants()
            .filter_map(ast::PathExpr::cast)
            .any(|path| {
                path.syntax().text_range().start() > await_node.syntax().text_range().end()
                    && path
                        .path()
                        .is_some_and(|path| path.syntax().text().to_string() == name_text)
            });
        let shadowed = body
            .syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
            .filter_map(|pattern| pattern.name())
            .any(|other| {
                other.text() == name_text && other.syntax().text_range().start() != name.start()
            });
        let dropped = body
            .syntax()
            .descendants()
            .filter_map(ast::CallExpr::cast)
            .any(|call| {
                call.syntax().text_range().start() < await_node.syntax().text_range().start()
                    && call
                        .syntax()
                        .text()
                        .to_string()
                        .split_whitespace()
                        .collect::<String>()
                        == format!("drop({name_text})")
            });
        if dropped {
            return None;
        }
        Some(Self {
            initializer: initializer.syntax().text_range(),
            name,
            live_use_after_await,
            shadowed,
        })
    }

    pub fn questions(&self) -> [whippy_evidence::Ask; 2] {
        [
            crate::ask(self.initializer, Want::Type),
            crate::ask(self.initializer, Want::NeedsDrop),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, settings: &Settings) -> Option<Candidate> {
        let Type::Adt { path, .. } =
            facts.type_of(crate::ask(self.initializer, Want::Type).span)?
        else {
            return None;
        };
        let needs_drop = crate::ask(self.initializer, Want::NeedsDrop);
        let is_live = self.live_use_after_await && !self.shadowed
            || facts.holds(needs_drop.span, needs_drop.want);
        (is_live
            && settings
                .await_holding_invalid_types
                .iter()
                .any(|restriction| restriction.path == *path))
        .then_some(Candidate {
            lint: &LINT,
            range: self.name,
            message: "holding a disallowed type across an await point",
        })
    }
}

#[cfg(test)]
#[path = "tests/await_holding_invalid_type.rs"]
mod tests;
