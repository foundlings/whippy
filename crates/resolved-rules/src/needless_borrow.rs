use ra_ap_syntax::{ast::HasName, AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_borrow",
    groups: &["clippy::style", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

/// A written borrow in a supported coercion or receiver position.
#[derive(Clone, Debug)]
pub struct Borrow {
    pub range: TextRange,
    asked: TextRange,
    edit: Edit,
    generic: GenericArgument,
}

#[derive(Clone, Debug)]
enum GenericArgument {
    Other,
    Temporary,
    PathLiteral(crate::SourceEdit),
}

fn path_literal(borrow: &ast::RefExpr) -> Option<crate::SourceEdit> {
    let args = ast::ArgList::cast(borrow.syntax().parent()?)?;
    let method = ast::MethodCallExpr::cast(args.syntax().parent()?)?;
    if method.name_ref()?.text() != "join" {
        return None;
    }
    let mut value = ast::Expr::RefExpr(borrow.clone());
    while let ast::Expr::RefExpr(reference) = value {
        if reference.mut_token().is_some() || reference.raw_token().is_some() {
            return None;
        }
        value = reference.expr()?;
    }
    let ast::Expr::Literal(literal) = value else {
        return None;
    };
    if !matches!(literal.kind(), ast::LiteralKind::String(_))
        || borrow
            .syntax()
            .descendants_with_tokens()
            .any(|token| token.kind() == ra_ap_syntax::SyntaxKind::COMMENT)
    {
        return None;
    }
    Some(crate::SourceEdit {
        range: borrow.syntax().text_range(),
        replacement: literal.to_string(),
    })
}

#[derive(Clone, Debug)]
enum Edit {
    None,
    Pattern(String),
    Receiver(String),
}

impl Borrow {
    #[must_use]
    pub fn macro_patterns(node: &SyntaxNode) -> Vec<Self> {
        let Some(call) = ast::MacroCall::cast(node.clone()) else {
            return Vec::new();
        };
        let Some(tree) = call.token_tree() else {
            return Vec::new();
        };
        let mut sites = Vec::new();
        for token in tree
            .syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        {
            if token.kind() != ra_ap_syntax::SyntaxKind::REF_KW {
                continue;
            }
            if let Some(name) = ra_ap_syntax::algo::next_non_trivia_token(token.clone())
                && name.kind() == ra_ap_syntax::SyntaxKind::IDENT
            {
                let range = token.text_range().cover(name.text_range());
                sites.push(Self {
                    range,
                    asked: range,
                    edit: Edit::Pattern(name.text().to_owned()),
                    generic: GenericArgument::Other,
                });
            }
        }
        sites
    }

    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(pat) = ast::IdentPat::cast(node.clone()) {
            pat.ref_token()?;
            if pat.mut_token().is_some() || pat.pat().is_some() {
                return None;
            }
            let range = node.text_range();
            return Some(Self {
                range,
                asked: range,
                edit: Edit::Pattern(pat.name()?.to_string()),
                generic: GenericArgument::Other,
            });
        }
        let borrow = ast::RefExpr::cast(node.clone())?;
        if borrow.raw_token().is_some() {
            return None;
        }
        let mut argument = node.clone();
        while let Some(parent) = argument
            .parent()
            .filter(|parent| ast::ParenExpr::can_cast(parent.kind()))
        {
            argument = parent;
        }
        let parent = argument.parent()?;
        let eligible = if let Some(tuple) = ast::TupleExpr::cast(parent.clone()) {
            let outer = tuple.syntax().parent()?;
            borrow.mut_token().is_none()
                && (ast::LetStmt::cast(outer.clone())
                    .is_some_and(|binding| matches!(binding.ty(), Some(ast::Type::TupleType(_))))
                    || ast::ArgList::cast(outer)
                        .and_then(|args| args.syntax().parent())
                        .is_some_and(|call| {
                            ast::CallExpr::can_cast(call.kind())
                                || ast::MethodCallExpr::can_cast(call.kind())
                        }))
        } else if let Some(binding) = ast::LetStmt::cast(parent.clone()) {
            matches!(binding.ty(), Some(ast::Type::RefType(_)))
        } else if let Some(arm) = ast::MatchArm::cast(parent.clone()) {
            let list = ast::MatchArmList::cast(arm.syntax().parent()?)?;
            let matched = ast::MatchExpr::cast(list.syntax().parent()?)?;
            let outer = matched.syntax().parent()?;
            ast::ArgList::can_cast(outer.kind())
                || ast::LetStmt::cast(outer).is_some_and(|binding| {
                    matches!(binding.ty(), Some(ast::Type::RefType(_)))
                        || (binding.ty().is_none() && borrow.mut_token().is_none())
                })
        } else if let Some(list) = ast::StmtList::cast(parent.clone()) {
            borrow.mut_token().is_none()
                && list.syntax().parent()?.parent()?.kind() == ra_ap_syntax::SyntaxKind::MATCH_ARM
        } else if let Some(exit) = ast::BreakExpr::cast(parent.clone()) {
            borrow.mut_token().is_none()
                && exit.lifetime().is_none()
                && exit
                    .syntax()
                    .ancestors()
                    .any(|n| ast::MatchArm::can_cast(n.kind()))
        } else if let Some(list) = ast::ArgList::cast(parent.clone()) {
            let call = list.syntax().parent()?;
            ast::CallExpr::can_cast(call.kind()) || ast::MethodCallExpr::can_cast(call.kind())
        } else if let Some(call) = ast::MethodCallExpr::cast(parent.clone()) {
            call.receiver()
                .is_some_and(|receiver| receiver.syntax() == &argument)
        } else if let Some(call) = ast::CallExpr::cast(parent.clone()) {
            let mut operand = borrow.expr()?;
            while let ast::Expr::ParenExpr(group) = operand {
                operand = group.expr()?;
            }
            matches!(operand, ast::Expr::FieldExpr(_))
                && call
                    .expr()
                    .is_some_and(|callee| callee.syntax() == &argument)
        } else {
            ast::FieldExpr::can_cast(parent.kind())
        };
        eligible.then(|| Self {
            range: crate::code_range(&argument),
            asked: argument.text_range(),
            edit: match borrow.expr() {
                Some(ast::Expr::PathExpr(path)) if ast::MethodCallExpr::can_cast(parent.kind()) => {
                    Edit::Receiver(path.to_string())
                },
                _ => Edit::None,
            },
            generic: if ast::ArgList::can_cast(parent.kind())
                && parent
                    .parent()
                    .is_some_and(|outer| ast::CallExpr::can_cast(outer.kind()))
                && matches!(
                    borrow.expr(),
                    Some(ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_))
                ) {
                GenericArgument::Temporary
            } else if let Some(edit) = path_literal(&borrow) {
                GenericArgument::PathLiteral(edit)
            } else {
                GenericArgument::Other
            },
        })
    }

    #[must_use]
    pub fn generic_question(&self) -> Option<Ask> {
        (!matches!(self.generic, GenericArgument::Other))
            .then(|| crate::ask(self.asked, Want::TemporaryGenericBorrow))
    }

    #[must_use]
    pub fn literal_edit(&self) -> Option<&crate::SourceEdit> {
        match &self.generic {
            GenericArgument::PathLiteral(edit) => Some(edit),
            GenericArgument::Other | GenericArgument::Temporary => None,
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.asked, Want::NeedlessBorrow)
    }

    #[must_use]
    pub fn changes(&self, facts: &Facts) -> Option<(Candidate, Vec<crate::SourceEdit>)> {
        let ask = self.question();
        let whippy_evidence::Answer::Spans(spans) = facts.answer(ask.span, ask.want)? else {
            return None;
        };
        let (message, replacement) = match &self.edit {
            Edit::None => return None,
            Edit::Pattern(name) => ("this pattern creates a reference to a reference", name),
            Edit::Receiver(name) => (
                "this expression borrows a value the compiler would automatically borrow",
                name,
            ),
        };
        let changes = spans
            .iter()
            .map(|span| crate::SourceEdit {
                range: TextRange::new(span.start.into(), span.end.into()),
                replacement: replacement.clone(),
            })
            .collect();
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message,
            },
            changes,
        ))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let asked = self.question();
        facts.holds(asked.span, asked.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this expression creates a reference which is immediately dereferenced by the compiler",
        })
    }
}
