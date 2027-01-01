//! Diagnose directly initialized standard mutexes with primitive payloads.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, MutexAtomicType, Span, Want};
use whippy_levels::{Level, Lint};

use crate::SourceEdit;

pub static ATOMIC_LINT: Lint<'static> = Lint {
    name: "clippy::mutex_atomic",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};
pub struct Site {
    pub range: TextRange,
    call: TextRange,
    argument: String,
    annotation: Option<(TextRange, bool)>,
}

impl Site {
    #[must_use]
    pub fn local(node: &SyntaxNode) -> Option<Self> {
        let local = ast::LetStmt::cast(node.clone())?;
        let initializer = peel(local.initializer()?)?;
        let ast::Expr::CallExpr(call) = initializer else {
            return None;
        };
        let annotation = local
            .ty()
            .and_then(|ty| include_colon(ty.syntax()).map(|range| (range, false)));
        Self::from_call(call, annotation)
    }

    #[must_use]
    pub fn static_item(node: &SyntaxNode) -> Option<Self> {
        let item = ast::Static::cast(node.clone())?;
        let initializer = item
            .syntax()
            .children()
            .filter_map(ast::Expr::cast)
            .last()?;
        let ast::Expr::CallExpr(call) = peel(initializer)? else {
            return None;
        };
        Self::from_call(call, Some((item.ty()?.syntax().text_range(), true)))
    }

    fn from_call(call: ast::CallExpr, annotation: Option<(TextRange, bool)>) -> Option<Self> {
        if call
            .syntax()
            .ancestors()
            .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
        {
            return None;
        }
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        let path = callee.path()?;
        if path.segment()?.name_ref()?.text() != "new" || path.qualifier().is_none() {
            return None;
        }
        let argument = call.arg_list()?.args().next()?;
        Some(Self {
            range: call.syntax().text_range(),
            call: call.syntax().text_range(),
            argument: argument.syntax().text().to_string(),
            annotation,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: span(self.call),
            want: Want::MutexAtomicType,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, Vec<SourceEdit>)> {
        let Some(Answer::MutexAtomicType(Some(atomic))) =
            facts.answer(self.question().span, Want::MutexAtomicType)
        else {
            return None;
        };
        let atomic = *atomic;
        let lint = if atomic.integer_lint() {
            &crate::mutex_integer::LINT
        } else {
            &ATOMIC_LINT
        };
        let candidate = Candidate {
            lint,
            range: self.range,
            message: "using a `Mutex` where an atomic would do",
        };
        let name = atomic.name();
        let mut edits = vec![SourceEdit {
            range: self.call,
            replacement: format!("std::sync::atomic::{name}::new({})", self.argument),
        }];
        if let Some((range, required)) = self.annotation {
            let replacement = if required {
                format!("std::sync::atomic::{name}")
            } else {
                String::new()
            };
            edits.push(SourceEdit { range, replacement });
        }
        Some((candidate, edits))
    }
}

fn peel(mut expression: ast::Expr) -> Option<ast::Expr> {
    loop {
        match expression {
            ast::Expr::ParenExpr(paren) => expression = paren.expr()?,
            ast::Expr::BlockExpr(block) => expression = block.stmt_list()?.tail_expr()?,
            _ => return Some(expression),
        }
    }
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

fn include_colon(ty: &SyntaxNode) -> Option<TextRange> {
    let end = ty.text_range().end();
    let mut previous = ty.first_token()?.prev_token();
    while previous
        .as_ref()
        .is_some_and(|token| token.kind() == SyntaxKind::WHITESPACE)
    {
        previous = previous.and_then(|token| token.prev_token());
    }
    let colon = previous.filter(|token| token.kind() == SyntaxKind::COLON)?;
    Some(TextRange::new(colon.text_range().start(), end))
}

trait AtomicName {
    fn name(self) -> &'static str;
    fn integer_lint(self) -> bool;
}
impl AtomicName for MutexAtomicType {
    fn name(self) -> &'static str {
        match self {
            Self::Bool => "AtomicBool",
            Self::Pointer => "AtomicPtr",
            Self::Usize => "AtomicUsize",
            Self::Isize => "AtomicIsize",
            Self::U8 => "AtomicU8",
            Self::U16 => "AtomicU16",
            Self::U32 => "AtomicU32",
            Self::U64 => "AtomicU64",
            Self::I8 => "AtomicI8",
            Self::I16 => "AtomicI16",
            Self::I32 => "AtomicI32",
            Self::I64 => "AtomicI64",
        }
    }

    fn integer_lint(self) -> bool {
        matches!(
            self,
            Self::U8
                | Self::U16
                | Self::U32
                | Self::U64
                | Self::I8
                | Self::I16
                | Self::I32
                | Self::I64
        )
    }
}
