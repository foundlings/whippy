use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Constant, Definition, Facts, Owner, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::chunks_exact_to_as_chunks",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    call: TextRange,
    argument: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !crate::written_msrv::supports_at(node, (1, 88)) {
            return None;
        }
        if node.ancestors().skip(1).any(|parent| {
            ast::IfExpr::can_cast(parent.kind()) || ast::MatchExpr::can_cast(parent.kind())
        }) {
            return None;
        }
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if !matches!(call.name_ref()?.text(), "chunks_exact" | "chunks_exact_mut") {
            return None;
        }
        let list = call.arg_list()?;
        let mut arguments = list.args();
        let argument = arguments.next()?;
        if arguments.next().is_some() {
            return None;
        }
        Some(Self {
            range: call.name_ref()?.syntax().text_range(),
            call: node.text_range(),
            argument: argument.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.argument, Want::DirectConstant)
    }

    #[must_use]
    pub fn const_evaluatable_ask(&self) -> whippy_evidence::Ask {
        ask(self.argument, Want::ConstEvaluatable)
    }

    #[must_use]
    pub fn definition_ask(&self) -> whippy_evidence::Ask {
        ask(self.call, Want::Definition)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let direct = facts.answer(crate::span(self.argument), Want::DirectConstant);
        let const_evaluatable = facts.answer(crate::span(self.argument), Want::ConstEvaluatable);
        match direct {
            Some(Answer::Constant(Constant::Integer(count))) if *count > 0 => {},
            Some(Answer::Constant(Constant::Integer(_))) => return None,
            _ if const_evaluatable == Some(&Answer::Holds(true)) => {},
            _ => return None,
        }
        let method = match facts.definition(crate::span(self.call)) {
            Some(Definition::Method {
                owner: Owner::NonAdt,
                name,
            }) => name,
            _ => return None,
        };
        if !matches!(method.as_str(), "chunks_exact" | "chunks_exact_mut") {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "using `chunks_exact` with a constant chunk size",
        })
    }
}

#[cfg(test)]
#[path = "tests/chunks_exact_to_as_chunks.rs"]
mod tests;
