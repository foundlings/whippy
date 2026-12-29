use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_hash_one",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    build: TextRange,
    hash: TextRange,
    finish: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        if !crate::written_msrv::supports_at(node, (1, 71)) {
            return None;
        }
        let local = ast::LetStmt::cast(node.clone())?;
        let ast::Pat::IdentPat(binding) = local.pat()? else {
            return None;
        };
        if binding.mut_token().is_none() {
            return None;
        }
        let hasher = binding.name()?.text().to_string();
        let initializer = ast::MethodCallExpr::cast(local.initializer()?.syntax().clone())?;
        if initializer.name_ref()?.text() != "build_hasher"
            || initializer.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let list = ast::StmtList::cast(local.syntax().parent()?)?;
        let mut statements = list
            .statements()
            .skip_while(|statement| statement.syntax().text_range() != local.syntax().text_range());
        let _ = statements.next()?;
        let ast::Stmt::ExprStmt(hash_statement) = statements.next()? else {
            return None;
        };
        if hash_statement.semicolon_token().is_none() {
            return None;
        }
        let hash_call = ast::MethodCallExpr::cast(hash_statement.expr()?.syntax().clone())?;
        if hash_call.name_ref()?.text() != "hash" {
            return None;
        }
        let argument = hash_call.arg_list()?.args().next()?;
        if argument.syntax().text().to_string() != format!("&mut {hasher}") {
            return None;
        }
        let hash_range = hash_call.syntax().text_range();
        let finish_statement = statements.find(|statement| refers_to(statement.syntax(), &hasher));
        if finish_statement.is_some()
            && list
                .tail_expr()
                .is_some_and(|tail| refers_to(tail.syntax(), &hasher))
        {
            return None;
        }
        let finish = match finish_statement {
            Some(ast::Stmt::LetStmt(statement))
                if statements.all(|statement| !refers_to(statement.syntax(), &hasher)) =>
            {
                ast::MethodCallExpr::cast(statement.initializer()?.syntax().clone())?
            },
            Some(ast::Stmt::ExprStmt(statement))
                if statement.semicolon_token().is_some()
                    && statements.all(|statement| !refers_to(statement.syntax(), &hasher)) =>
            {
                ast::MethodCallExpr::cast(statement.expr()?.syntax().clone())?
            },
            None => {
                let tail = list.tail_expr()?;
                if !refers_to(tail.syntax(), &hasher) {
                    return None;
                }
                ast::MethodCallExpr::cast(tail.syntax().clone())?
            },
            Some(_) => return None,
        };
        if finish.name_ref()?.text() != "finish"
            || finish.arg_list()?.args().next().is_some()
            || finish.receiver()?.syntax().text().to_string() != hasher
        {
            return None;
        }
        Some(Self {
            range: finish.syntax().text_range(),
            build: initializer.syntax().text_range(),
            hash: hash_range,
            finish: finish.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 3] {
        [
            ask(self.build, StandardItem::BuildHasherMethod),
            ask(self.hash, StandardItem::HashMethod),
            ask(self.finish, StandardItem::HasherFinish),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.asks()
            .into_iter()
            .all(|question| facts.holds(question.span, question.want))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "manual implementation of `BuildHasher::hash_one`",
            })
    }
}

fn refers_to(node: &ra_ap_syntax::SyntaxNode, name: &str) -> bool {
    node.descendants_with_tokens().any(|descendant| {
        descendant.as_token().is_some_and(|token| {
            token.kind() == ra_ap_syntax::SyntaxKind::IDENT && token.text() == name
        })
    })
}

fn ask(range: TextRange, item: StandardItem) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want: Want::StandardItem(item),
    }
}

#[cfg(test)]
#[path = "tests/manual_hash_one.rs"]
mod tests;
