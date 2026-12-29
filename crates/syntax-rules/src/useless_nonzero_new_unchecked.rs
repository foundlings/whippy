use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Definition, Facts, Origin, Owner, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::useless_nonzero_new_unchecked",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    definition: Ask,
    argument: Ask,
    initializer: Initializer,
}

#[derive(Clone, Copy)]
enum Initializer {
    LiteralNonzero,
    NeedsEvidence,
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let function = call.expr()?.syntax().text().to_string().replace(' ', "");
        let arguments = call.arg_list()?.args().collect::<Vec<_>>();
        if !function.contains("NonZero")
            || !function.ends_with("::new_unchecked")
            || arguments.len() != 1
        {
            return None;
        }
        if !always_const(node) || !crate::msrv::supports_at(node, (1, 83)) {
            return None;
        }
        let unsafe_block = node
            .ancestors()
            .filter_map(ast::BlockExpr::cast)
            .find(|block| {
                block.unsafe_token().is_some()
                    && block
                        .stmt_list()
                        .is_none_or(|list| list.statements().next().is_none())
                    && block
                        .stmt_list()
                        .and_then(|list| list.tail_expr())
                        .is_some_and(|tail| tail.syntax().text_range() == node.text_range())
            })
            .map(|block| block.syntax().text_range());
        let range = unsafe_block.unwrap_or(node.text_range());
        let argument = arguments.first()?;
        let literal = argument.syntax().text().to_string();
        let initializer = match literal.parse::<i128>() {
            Ok(value) if value != 0 => Initializer::LiteralNonzero,
            Ok(_) | Err(_) => Initializer::NeedsEvidence,
        };
        Some(Self {
            range,
            definition: crate::range_context::ask(node.text_range(), Want::Definition),
            argument: crate::range_context::ask(argument.syntax().text_range(), Want::Constant),
            initializer,
        })
    }

    #[must_use]
    pub fn ask(self) -> Ask {
        self.definition
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 2] {
        [self.definition, self.argument]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let standard = matches!(facts.definition(self.definition.span), Some(Definition::Method {
        owner: Owner::Inherent { origin: Origin::Builtin, path }, name
    }) if name == "new_unchecked" && (path.ends_with("num::nonzero::NonZero") || path.ends_with("num::NonZero")));
        let known_nonzero = matches!(self.initializer, Initializer::LiteralNonzero)
            || matches!(facts.answer(self.argument.span, Want::Constant), Some(Answer::Constant(Constant::Integer(value))) if *value != 0);
        (standard && known_nonzero).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "use `NonZero::new` and `unwrap` in this const context",
        })
    }
}

fn always_const(node: &SyntaxNode) -> bool {
    for parent in node.ancestors().skip(1) {
        if matches!(
            parent.kind(),
            SyntaxKind::CONST | SyntaxKind::STATIC | SyntaxKind::CONST_ARG
        ) || ast::BlockExpr::cast(parent.clone())
            .is_some_and(|block| block.const_token().is_some())
        {
            return true;
        }
        if ast::Fn::can_cast(parent.kind()) {
            return false;
        }
    }
    false
}

#[cfg(test)]
#[path = "tests/useless_nonzero_new_unchecked.rs"]
mod tests;
