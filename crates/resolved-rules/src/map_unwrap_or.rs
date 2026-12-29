use crate::{
    ask, code_range,
    written_msrv::{self, Msrv},
};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, MapFallbackForm, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::map_unwrap_or",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct MapFallback {
    pub range: TextRange,
    expression: TextRange,
    fallback: Fallback,
}

#[derive(Clone, Copy)]
enum Fallback {
    Explicit,
    Default(Msrv),
}

/// The written method on the other side of any grouping parentheses.
fn mapped(mut receiver: ast::Expr) -> Option<ast::MethodCallExpr> {
    while let ast::Expr::ParenExpr(paren) = receiver {
        receiver = paren.expr()?;
    }
    let ast::Expr::MethodCallExpr(call) = receiver else {
        return None;
    };
    (call.name_ref()?.text() == "map" && call.arg_list()?.args().count() == 1).then_some(call)
}

impl MapFallback {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        let arguments = call.arg_list()?.args().count();
        let fallback = match call.name_ref()?.text() {
            "unwrap_or" | "unwrap_or_else" if arguments == 1 => Fallback::Explicit,
            "unwrap_or_default" if arguments == 0 => {
                Fallback::Default(written_msrv::inherited(node)?)
            },
            _ => return None,
        };
        mapped(call.receiver()?)?;
        Some(Self {
            range: code_range(node),
            expression: node.text_range(),
            fallback,
        })
    }

    #[must_use]
    pub fn available(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
        match self.fallback {
            Fallback::Explicit => true,
            Fallback::Default(msrv) => supports_default(msrv, configured, manifest),
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.expression, Want::MapFallback)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: match self.fallback {
                    Fallback::Explicit => {
                        "called map followed by an explicit fallback on an Option or Result"
                    },
                    Fallback::Default(_) => {
                        "called map followed by a default fallback on an Option or Result"
                    },
                },
            })
    }
}

fn supports_default(msrv: Msrv, configured: Option<&str>, manifest: Option<(u64, u64)>) -> bool {
    match msrv {
        Msrv::Explicit(major, minor) => (major, minor) >= (1, 98),
        Msrv::Unspecified => match configured {
            Some(text) => written_msrv::parse(text).is_some_and(|v| v >= (1, 98)),
            None => manifest.is_none_or(|v| v >= (1, 98)),
        },
    }
}

pub struct MacroFallback {
    pub range: TextRange,
    msrv: Option<Msrv>,
}

impl MacroFallback {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Self {
        Self {
            range: node.text_range(),
            msrv: written_msrv::inherited(node),
        }
    }

    #[must_use]
    pub fn question(&self, configured: Option<&str>, manifest: Option<(u64, u64)>) -> Ask {
        let form = if self
            .msrv
            .is_some_and(|version| supports_default(version, configured, manifest))
        {
            MapFallbackForm::IncludeDefault
        } else {
            MapFallbackForm::Explicit
        };
        ask(self.range, Want::MacroMapFallback(form))
    }
}

pub fn macro_candidates(facts: &Facts, question: Ask) -> impl Iterator<Item = Candidate> + '_ {
    let spans = match facts.answer(question.span, question.want) {
        Some(Answer::Spans(spans)) => spans.as_slice(),
        _ => &[],
    };
    spans.iter().map(|span| Candidate {
        lint: &LINT,
        range: TextRange::new(span.start.into(), span.end.into()),
        message: "called map followed by a fallback on an Option or Result",
    })
}
