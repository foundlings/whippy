use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};

#[derive(Clone, Copy)]
pub struct Site {
    constructor: Ask,
    parse: Ask,
    method: TextRange,
    in_loop: bool,
}

impl Site {
    pub fn is_in_loop(&self) -> bool {
        self.in_loop
    }

    pub fn range(&self) -> TextRange {
        TextRange::new(self.constructor.span.start.into(), self.constructor.span.end.into())
    }

    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let path = call.expr()?;
        if !path.syntax().text().to_string().ends_with("::new") {
            return None;
        }
        let arg = call.arg_list()?.args().next()?;
        let literal = ast::Literal::cast(arg.syntax().clone())?;
        let token = literal
            .syntax()
            .children_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .find(|token| token.kind() == SyntaxKind::STRING)?;
        let text = token.text();
        let _pattern = if let Some(raw) = text.strip_prefix('r') {
            let (hashes, rest) = raw.split_once('"')?;
            let (body, close) = rest.rsplit_once('"')?;
            if close != hashes || !hashes.bytes().all(|byte| byte == b'#') {
                return None;
            }
            body
        } else {
            let body = text.strip_prefix('"')?.strip_suffix('"')?;
            if body.contains('\\') {
                return None;
            }
            body
        };
        let range = call.syntax().text_range();
        let in_loop = node
            .ancestors()
            .skip(1)
            .find(|parent| {
                ast::LoopExpr::can_cast(parent.kind())
                    || ast::ForExpr::can_cast(parent.kind())
                    || ast::WhileExpr::can_cast(parent.kind())
            })
            .is_some_and(|parent| {
                let has_break = parent
                    .descendants()
                    .any(|child| ast::BreakExpr::can_cast(child.kind()));
                let false_while = ast::WhileExpr::cast(parent.clone()).is_some_and(|_| {
                    parent
                    .children()
                    .filter_map(ast::Expr::cast)
                    .next()
                    .is_some_and(|condition| {
                        condition.syntax().text().to_string().trim() == "false"
                    })
                });
                !has_break && !false_while
            });
        Some(Self {
            constructor: Ask {
                span: span(range),
                want: Want::RegexConstructor,
            },
            parse: Ask {
                span: span(arg.syntax().text_range()),
                want: Want::RegexPattern,
            },
            method: path.syntax().text_range(),
            in_loop,
        })
    }

    pub fn asks(&self) -> [Ask; 2] {
        [self.constructor, self.parse]
    }

    pub fn invalid(&self, facts: &Facts) -> Option<Candidate> {
        if !matches!(
            facts.answer(self.constructor.span, self.constructor.want),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        let invalid = match facts.answer(self.parse.span, self.parse.want) {
            Some(Answer::Spans(spans)) => spans.first().copied(),
            _ => None,
        };
        invalid.map(|span| Candidate {
            lint: &crate::invalid_regex::LINT,
            range: TextRange::new(span.start.into(), span.end.into()),
            message: "invalid regular expression pattern",
        })
    }

    pub fn in_loop(&self, facts: &Facts) -> Option<Candidate> {
        if !self.in_loop
            || !matches!(
                facts.answer(self.constructor.span, self.constructor.want),
                Some(Answer::Holds(true))
            )
        {
            return None;
        }
        Some(Candidate {
            lint: &crate::regex_creation_in_loops::LINT,
            range: self.method,
            message: "compiling a regex in a loop",
        })
    }
}

fn span(range: TextRange) -> whippy_evidence::Span {
    whippy_evidence::Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

