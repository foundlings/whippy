use ra_ap_syntax::ast::HasName;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::naive_bytecount",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
    haystack: String,
    needle: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "count" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(filter) = call.receiver()? else {
            return None;
        };
        if filter.name_ref()?.text() != "filter" {
            return None;
        }
        let mut args = filter.arg_list()?.args();
        let predicate = args.next()?;
        if args.next().is_some() {
            return None;
        }
        let ast::Expr::ClosureExpr(closure) = predicate else {
            return None;
        };
        let params = closure.param_list()?.params().collect::<Vec<_>>();
        let [param] = params.as_slice() else {
            return None;
        };
        let mut pattern = param.pat()?;
        while let ast::Pat::RefPat(reference) = pattern {
            pattern = reference.pat()?;
        }
        let ast::Pat::IdentPat(binding) = pattern else {
            return None;
        };
        let binding_name = binding.name()?.text().to_string();
        let body = closure.body()?;
        let ast::Expr::BinExpr(binary) = body else {
            return None;
        };
        if binary.op_token()?.text() != "==" {
            return None;
        }
        let left = binary.lhs()?;
        let right = binary.rhs()?;
        let needle = if is_binding(left.clone(), &binding_name) {
            right
        } else if is_binding(right.clone(), &binding_name) {
            left
        } else {
            return None;
        };
        let iterator = filter.receiver()?;
        let haystack = match &iterator {
            ast::Expr::MethodCallExpr(iter)
                if iter.name_ref().is_some_and(|name| name.text() == "iter")
                    && iter
                        .arg_list()
                        .is_some_and(|args| args.args().next().is_none()) =>
            {
                iter.receiver()?
            },
            _ => iterator,
        };
        let range = call.syntax().text_range();
        Some(Self {
            range,
            question: crate::ask(range, Want::ByteSliceCount),
            haystack: haystack.syntax().text().to_string(),
            needle: needle.syntax().text().to_string(),
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(
            facts.answer(self.question.span, Want::ByteSliceCount),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        Some((
            Candidate {
                range: self.range,
                lint: &LINT,
                message: "you appear to be counting bytes the naive way",
            },
            crate::SourceEdit {
                range: self.range,
                replacement: format!("bytecount::count({}, {})", self.haystack, self.needle),
            },
        ))
    }
}

fn is_binding(mut expression: ast::Expr, name: &str) -> bool {
    loop {
        expression = match expression {
            ast::Expr::ParenExpr(paren) => {
                let Some(inner) = paren.expr() else {
                    return false;
                };
                inner
            },
            ast::Expr::PrefixExpr(prefix)
                if prefix.op_token().is_some_and(|op| op.text() == "*") =>
            {
                let Some(inner) = prefix.expr() else {
                    return false;
                };
                inner
            },
            _ => break,
        };
    }
    matches!(expression, ast::Expr::PathExpr(path) if path.path().is_some_and(|path| path.syntax().text() == name))
}

#[cfg(test)]
#[path = "tests/naive_bytecount.rs"]
mod tests;
