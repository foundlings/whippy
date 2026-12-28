//! Report expression statements made only from literal values and pure operators.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::no_effect",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let statement = ast::ExprStmt::cast(node.clone())?;
    let expression = statement.expr()?;
    let tokens: Vec<_> = expression
        .syntax()
        .descendants_with_tokens()
        .filter_map(|part| part.into_token())
        .filter(|token| !token.kind().is_trivia())
        .collect();
    if tokens.is_empty() {
        return None;
    }
    if tokens.iter().any(|token| {
        matches!(token.kind(), SyntaxKind::L_PAREN)
            && tokens
                .iter()
                .position(|candidate| candidate == token)
                .is_some_and(|index| {
                    index > 0 && matches!(tokens[index - 1].kind(), SyntaxKind::IDENT)
                })
    }) {
        return None;
    }
    if !tokens.iter().all(|token| {
        matches!(
            token.kind(),
            SyntaxKind::INT_NUMBER
                | SyntaxKind::FLOAT_NUMBER
                | SyntaxKind::CHAR
                | SyntaxKind::STRING
                | SyntaxKind::BYTE
                | SyntaxKind::BYTE_STRING
                | SyntaxKind::TRUE_KW
                | SyntaxKind::FALSE_KW
                | SyntaxKind::L_PAREN
                | SyntaxKind::R_PAREN
                | SyntaxKind::L_BRACK
                | SyntaxKind::R_BRACK
                | SyntaxKind::COMMA
                | SyntaxKind::PLUS
                | SyntaxKind::MINUS
                | SyntaxKind::STAR
                | SyntaxKind::AMP
                | SyntaxKind::DOT
                | SyntaxKind::DOT2
                | SyntaxKind::DOT2EQ
                | SyntaxKind::BANG
                | SyntaxKind::AS_KW
                | SyntaxKind::COLON2
                | SyntaxKind::IDENT
        )
    }) {
        return None;
    }
    if tokens.iter().any(|token| token.kind() == SyntaxKind::IDENT) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: statement.syntax().text_range(),
        message: "statement with no effect",
    })
}

#[cfg(test)]
#[path = "tests/no_effect.rs"]
mod tests;
