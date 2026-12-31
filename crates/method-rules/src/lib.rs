use ra_ap_syntax::{AstNode, SyntaxNode, TextRange};
use whippy_call_site::{CallSite, Invocation};
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner as Provider, Span, Type, Want};

pub mod unwrap_used;
pub mod expect_used;
pub mod unused_self;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Value,
    Error,
}

pub struct Site {
    side: Side,
    pub range: TextRange,
    pub context: Context,
}

#[derive(Clone, Copy)]
pub enum Context {
    Runtime,
    Constant,
}

pub struct Evidence<'a> {
    pub site: &'a Site,
    pub definition: Option<&'a Definition>,
    pub receiver: Option<&'a Type>,
}

#[cfg(test)]
fn example(context: Context) -> Site {
    Site {
        side: Side::Value,
        range: TextRange::new(1.into(), 20.into()),
        context,
    }
}

impl Evidence<'_> {
    fn checked_owner(&self) -> Option<Owner> {
        let Some(Definition::Method {
            owner:
                Provider::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
            name,
        }) = self.definition
        else {
            return None;
        };
        let side = match name.as_str() {
            "unwrap" | "expect" => Side::Value,
            "unwrap_err" | "expect_err" => Side::Error,
            _ => return None,
        };
        if side != self.site.side {
            return None;
        }
        match path.as_str() {
            "option::Option" if side == Side::Value => Some(Owner::Option),
            "result::Result" => {
                let Some(Type::Adt {
                    origin: Origin::Builtin,
                    path,
                    arguments,
                }) = self.receiver
                else {
                    return None;
                };
                let [ok, err] = arguments.as_slice() else {
                    return None;
                };
                let opposite = match side {
                    Side::Value => err,
                    Side::Error => ok,
                };
                let reachable = !matches!(opposite, Type::Unknown | Type::Never | Type::EmptyEnum);
                (path == "result::Result" && reachable).then_some(Owner::Result)
            },
            _ => None,
        }
    }
}
enum Owner {
    Option,
    Result,
}

pub enum Method {
    Unwrap,
    Expect,
}
fn named(name: &str) -> Option<(Method, Side)> {
    match name {
        "unwrap" => Some((Method::Unwrap, Side::Value)),
        "unwrap_err" => Some((Method::Unwrap, Side::Error)),
        "expect" => Some((Method::Expect, Side::Value)),
        "expect_err" => Some((Method::Expect, Side::Error)),
        _ => None,
    }
}

pub struct Request {
    method: Method,
    receiver: Option<Span>,
    site: Site,
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

impl Request {
    #[must_use]
    pub fn target(&self) -> (TextRange, &'static whippy_levels::Lint<'static>) {
        let lint = match self.method {
            Method::Unwrap => &unwrap_used::LINT,
            Method::Expect => &expect_used::LINT,
        };
        (self.site.range, lint)
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let definition = Ask {
            span: span(self.site.range),
            want: Want::Definition,
        };
        std::iter::once(definition)
            .chain(self.receiver.map(|receiver| Ask {
                span: receiver,
                want: Want::Type,
            }))
            .collect()
    }

    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        use ra_ap_syntax::SyntaxKind;
        let call = CallSite::lower(node)?;
        let (method, side) = named(call.name.text())?;
        let receiver = match &call.invocation {
            Invocation::Dot(method) => method.receiver(),
            Invocation::Qualified { first, .. } => Some(first.clone()),
        };
        let constant = node.ancestors().any(|parent| {
            matches!(
                parent.kind(),
                SyntaxKind::CONST
                    | SyntaxKind::STATIC
                    | SyntaxKind::CONST_ARG
                    | SyntaxKind::ARRAY_TYPE
                    | SyntaxKind::VARIANT
            ) || matches!(parent.kind(), SyntaxKind::FN | SyntaxKind::BLOCK_EXPR)
                && parent
                    .children_with_tokens()
                    .any(|token| token.kind() == SyntaxKind::CONST_KW)
        });
        Some(Self {
            method,
            receiver: receiver.map(|expr| span(expr.syntax().text_range())),
            site: Site {
                side,
                range: node.text_range(),
                context: if constant {
                    Context::Constant
                } else {
                    Context::Runtime
                },
            },
        })
    }

    /// The same rules on a call the caller wrote inside a macro invocation.
    #[must_use]
    pub fn expanded(
        site: &whippy_evidence::Site,
        context: Context,
        settings: &whippy_clippy_config::settings::Settings,
        test: Target,
    ) -> Option<whippy_candidate::Candidate> {
        let Definition::Method { name, .. } = &site.definition else {
            return None;
        };
        let (method, side) = named(name)?;
        let request = Self {
            method,
            receiver: None,
            site: Site {
                side,
                range: TextRange::new(site.at.start.into(), site.at.end.into()),
                context,
            },
        };
        request.decide(
            &Evidence {
                site: &request.site,
                definition: Some(&site.definition),
                receiver: site.receiver.as_ref(),
            },
            settings,
            test,
        )
    }

    fn decide(
        &self,
        evidence: &Evidence<'_>,
        settings: &whippy_clippy_config::settings::Settings,
        test: Target,
    ) -> Option<whippy_candidate::Candidate> {
        match self.method {
            Method::Unwrap if !(test == Target::Test && settings.allow_unwrap_in_tests) => {
                unwrap_used::check(evidence, settings)
            },
            Method::Expect if !(test == Target::Test && settings.allow_expect_in_tests) => {
                expect_used::check(evidence, settings)
            },
            Method::Unwrap | Method::Expect => None,
        }
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        settings: &whippy_clippy_config::settings::Settings,
        test: Target,
    ) -> Option<whippy_candidate::Candidate> {
        let evidence = Evidence {
            site: &self.site,
            definition: facts.definition(span(self.site.range)),
            receiver: self.receiver.and_then(|receiver| facts.type_of(receiver)),
        };
        self.decide(&evidence, settings, test)
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Normal,
    Test,
}
