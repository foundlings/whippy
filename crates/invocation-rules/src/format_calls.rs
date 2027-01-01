use ra_ap_syntax::{
    AstNode, Edition, SyntaxKind, TextRange, TextSize,
    ast::{self, HasGenericArgs, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, DisplayReceiver, Facts, FormatCapture, MacroOperand, Origin, Want};
use whippy_levels::Lint;

use crate::{
    format_template::{Template, Use, Value, translated},
    output_format::{Parsed, string},
};

pub(crate) const FORMAT_MACROS: &[&str] = &[
    "format",
    "format_args",
    "print",
    "println",
    "eprint",
    "eprintln",
    "write",
    "writeln",
    "panic",
    "todo",
    "unimplemented",
    "unreachable",
    "assert",
    "debug_assert",
    "assert_eq",
    "assert_ne",
    "debug_assert_eq",
    "debug_assert_ne",
];

fn function_item_references(format: &Format<'_>) -> Vec<Check> {
    format
        .template
        .placeholders
        .iter()
        .filter_map(|placeholder| {
            if !placeholder.pointer {
                return None;
            }
            let (range, evidence) = match placeholder.value {
                Value::Argument(index) => {
                    let expression = format.expression(index)?;
                    let range = format.source(expression.syntax().text_range())?;
                    (
                        range,
                        question(
                            range,
                            Want::MacroOperand(MacroOperand::Type(
                                FormatCapture::FunctionItemReference,
                            )),
                        ),
                    )
                },
                Value::Capture(capture) => {
                    let range = format.source(capture)?;
                    (
                        format.source(placeholder.range)?,
                        question(
                            range,
                            Want::FormatCapture(FormatCapture::FunctionItemReference),
                        ),
                    )
                },
            };
            Some(crate::function_item_references::check(range, evidence))
        })
        .collect()
}

pub(crate) struct Check {
    pub(crate) lint: &'static Lint<'static>,
    pub(crate) message: &'static str,
    pub(crate) range: TextRange,
    pub(crate) evidence: Option<Ask>,
}

impl Check {
    pub(crate) fn finding(&self, facts: &Facts) -> Option<Candidate> {
        let range = if let Some(ask) = self.evidence {
            let answer = facts.answer(ask.span, ask.want)?;
            if let Answer::DisplayReceiver(receiver) = answer {
                match receiver {
                    DisplayReceiver::Adjusted => {
                        TextRange::new(ask.span.start.into(), ask.span.end.into())
                    },
                    DisplayReceiver::Direct => self.range,
                    DisplayReceiver::Unsupported => return None,
                }
            } else if answer == &Answer::Holds(self.lint.name != crate::use_debug::LINT.name) {
                self.range
            } else {
                return None;
            }
        } else {
            self.range
        };
        Some(Candidate {
            lint: self.lint,
            range,
            message: self.message,
        })
    }
}

pub(crate) struct Written {
    // The shape comes from a standard macro spelling or a marked local wrapper.
    pub(crate) name: &'static str,
    pub(crate) wrapper: Option<String>,
    pub(crate) checks: Vec<Check>,
    manual_assert_edits: Vec<crate::manual_assert_eq::Edits>,
}

impl Written {
    pub(crate) fn lower<'a>(
        call: &ast::MacroCall,
        edition: Edition,
        wrappers: &crate::FormatWrappers,
        parsed: impl FnOnce() -> Option<&'a Parsed>,
    ) -> Option<Self> {
        let spelling = call.path()?.segment()?.name_ref()?;
        let name = FORMAT_MACROS
            .iter()
            .copied()
            .chain(["concat", "anyhow"])
            .find(|name| *name == spelling.text());
        let wrapper = (name.is_none() && wrappers.contains(call, spelling.text()))
            .then(|| spelling.text().to_owned());
        let name = name.or_else(|| wrapper.as_ref().map(|_| "format"))?;
        let range = call.syntax().text_range();
        let tree = call.token_tree()?;
        let mut checks = Vec::new();
        let mut manual_assert_edits = Vec::new();
        if wrapper.is_none() {
            checks.extend(crate::print_in_format_impl::check(call, name));
        }
        if matches!(name, "write" | "writeln") {
            checks.extend(crate::explicit_write::macro_check(call));
        }
        if name == "concat" {
            checks.extend(crate::useless_concat::check(call, range, edition, false));
        } else {
            if !(name == "format"
                || name.contains("assert")
                || tree.syntax().children_with_tokens().any(|part| {
                    part.as_token().is_some_and(|token| {
                        token.kind() == SyntaxKind::STRING && token.text().contains(['{', '\\'])
                    })
                }))
            {
                return (!checks.is_empty()).then_some(Self {
                    name,
                    wrapper,
                    checks,
                    manual_assert_edits,
                });
            }
            let forwarded;
            let format_arguments = if wrapper.is_some() {
                forwarded = crate::output_format::parse_forwarded_arguments(&tree, edition)?;
                Some(&forwarded)
            } else {
                parsed()
            };
            if let Some(Parsed {
                arguments,
                prefix,
                start,
            }) = format_arguments
            {
                let source = |range| translated(range, *prefix, *start);
                let operands = arguments.args().collect::<Vec<_>>();
                let template = match name {
                    "assert" | "debug_assert" => {
                        let condition = arguments.template()?;
                        checks.extend(crate::assertions_on_constants::check(
                            &condition,
                            range,
                            source(condition.syntax().text_range())?,
                            name,
                        ));
                        if operands.is_empty() {
                            let operand = source(condition.syntax().text_range())?;
                            checks.extend(crate::manual_assert_eq::check(
                                call,
                                &condition,
                                range,
                                operand,
                                name,
                                crate::constant(call.syntax()),
                            ));
                            if let Some(edits) =
                                crate::manual_assert_eq::edits(&condition, call, source)
                            {
                                manual_assert_edits.push(edits);
                            }
                        }
                        template_at(&operands, 0)
                    },
                    "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => {
                        let left = arguments.template()?;
                        if let Some(right) = operands.first().and_then(ast::FormatArgsArg::expr) {
                            checks.extend(crate::bool_assert_comparison::check(
                                &left, &right, range, source,
                            ));
                        }
                        template_at(&operands, 1)
                    },
                    "write" | "writeln" => template_at(&operands, 0),
                    _ => arguments
                        .template()
                        .map(|template| (template, operands.as_slice())),
                };
                if let Some((literal, operands)) = template
                    && let Some(token) = string(literal)
                {
                    let (names, expressions): (Vec<_>, Vec<_>) = operands
                        .iter()
                        .map(|arg| (arg.name().map(|name| name.text().to_string()), arg.expr()))
                        .unzip();
                    let name_ranges = operands
                        .iter()
                        .map(|argument| {
                            argument
                                .name()
                                .and_then(|name| source(name.syntax().text_range()))
                        })
                        .collect::<Vec<_>>();
                    if let Some(template) = Template::parse(&token, &names) {
                        let borrowed = call
                            .syntax()
                            .parent()
                            .and_then(|parent| parent.parent())
                            .and_then(ast::RefExpr::cast)
                            .filter(|reference| reference.mut_token().is_none())
                            .map(|reference| reference.syntax().text_range());
                        let model = Format {
                            range,
                            template: &template,
                            expressions: &expressions,
                            names: &names,
                            name_ranges: &name_ranges,
                            prefix: *prefix,
                            start: *start,
                        };
                        if wrapper.is_none() && matches!(name, "format" | "print" | "println") {
                            checks.extend(function_item_references(&model));
                        }
                        if wrapper.is_some() {
                            checks.extend(crate::format_in_format_args::checks(&model));
                            checks.extend(crate::unused_format_specs::checks(&model));
                            return (!checks.is_empty()).then_some(Self {
                                name,
                                wrapper,
                                checks,
                                manual_assert_edits,
                            });
                        }
                        crate::pointer_format::collect(&model, &mut checks);
                        crate::unnecessary_debug_formatting::collect(
                            call,
                            name,
                            &model,
                            &mut checks,
                        );
                        if name == "anyhow" {
                            return (!checks.is_empty()).then_some(Self {
                                name,
                                wrapper,
                                checks,
                                manual_assert_edits,
                            });
                        }
                        if matches!(name, "format" | "format_args" | "print" | "println") {
                            checks.extend(crate::named_arguments_used_positionally::checks(&model));
                        }
                        checks.extend(crate::format_in_format_args::checks(&model));
                        checks.extend(crate::unused_format_specs::checks(&model));
                        checks.extend(crate::use_debug::checks(call, name, &model));
                        checks.extend(crate::recursive_format_impl::checks(call, &model));
                        checks.extend(crate::to_string_in_format_args::checks(&model));
                        checks.extend(crate::uninlined_format_args::check(&model));
                        checks.extend(crate::useless_borrows_in_formatting::checks(&model));
                        if name == "format" {
                            checks.extend(crate::useless_format::check(&model, borrowed));
                        }
                        for expression in expressions.iter().flatten() {
                            if let ast::Expr::MacroExpr(nested) =
                                unparenthesized(expression.clone())
                                && let Some(nested) = nested.macro_call()
                                && let Some(range) = source(nested.syntax().text_range())
                            {
                                checks.extend(crate::useless_concat::check(
                                    &nested, range, edition, true,
                                ));
                            }
                        }
                    }
                }
            }
        }
        (!checks.is_empty()).then_some(Self {
            name,
            wrapper,
            checks,
            manual_assert_edits,
        })
    }

    pub(crate) fn manual_assert_edits(
        &self,
        range: TextRange,
    ) -> Option<&crate::manual_assert_eq::Edits> {
        self.manual_assert_edits
            .iter()
            .find(|edits| edits.call == range)
    }

    pub(crate) fn findings<'a>(
        &'a self,
        origin: Origin,
        path: &str,
        facts: &'a Facts,
    ) -> impl Iterator<Item = Candidate> + 'a {
        let standard = crate::standard(origin, path, &[self.name])
            || (self.name == "format"
                && origin == Origin::Builtin
                && path.split_once("::").is_some_and(|(library, path)| {
                    library == "alloc" && path.rsplit("::").next() == Some("format")
                }));
        let local_wrapper = self.wrapper.as_ref().is_some_and(|name| {
            origin == Origin::Local && path.rsplit("::").next() == Some(name.as_str())
        });
        let forwarded = origin == Origin::Dependency
            && matches!(path, "anyhow::anyhow" | "anyhow::macros::anyhow")
            && self.name == "anyhow";
        self.checks
            .iter()
            .filter(move |check| {
                standard
                    || local_wrapper
                    || (forwarded
                        && check.lint.name == crate::unnecessary_debug_formatting::LINT.name)
            })
            .filter_map(|check| check.finding(facts))
    }
}

fn template_at(
    arguments: &[ast::FormatArgsArg],
    index: usize,
) -> Option<(ast::Expr, &[ast::FormatArgsArg])> {
    let argument = arguments.get(index)?;
    if argument.eq_token().is_some() {
        return None;
    }
    Some((argument.expr()?, arguments.get(index.checked_add(1)?..)?))
}

pub(crate) struct Format<'a> {
    pub(crate) range: TextRange,
    pub(crate) template: &'a Template,
    expressions: &'a [Option<ast::Expr>],
    pub(crate) names: &'a [Option<String>],
    pub(crate) name_ranges: &'a [Option<TextRange>],
    prefix: TextSize,
    start: TextSize,
}

impl Format<'_> {
    pub(crate) fn explicit_count(&self) -> usize {
        self.expressions.len()
    }

    pub(crate) fn expression(&self, index: usize) -> Option<ast::Expr> {
        self.expressions
            .get(index)?
            .as_ref()
            .cloned()
            .map(unparenthesized)
    }

    pub(crate) fn source(&self, range: TextRange) -> Option<TextRange> {
        translated(range, self.prefix, self.start)
    }

    pub(crate) fn type_of(&self, value: &Value, kind: FormatCapture) -> Option<Ask> {
        match *value {
            Value::Argument(index) => {
                let expression = self.expression(index)?;
                let range = self.source(expression.syntax().text_range())?;
                Some(question(
                    range,
                    Want::MacroOperand(MacroOperand::Type(kind)),
                ))
            },
            Value::Capture(range) => Some(question(self.source(range)?, Want::FormatCapture(kind))),
        }
    }

    pub(crate) fn plain_arguments(&self) -> impl Iterator<Item = ast::Expr> + '_ {
        self.template
            .usage
            .iter()
            .enumerate()
            .filter(|(_, usage)| **usage == Use::Plain)
            .filter_map(|(index, _)| self.expression(index))
    }

    pub(crate) fn has_inlineable_argument(&self) -> bool {
        let mut found = false;
        for (index, usage) in self.template.usage.iter().enumerate() {
            if *usage == Use::Unused {
                continue;
            }
            let Some(ast::Expr::PathExpr(path)) = self.expression(index) else {
                return false;
            };
            let Some(path) = path.path() else {
                return false;
            };
            if path.qualifier().is_some() {
                return false;
            }
            let Some(segment) = path.segment() else {
                return false;
            };
            if path.as_single_name_ref().is_none() || segment.generic_arg_list().is_some() {
                return false;
            }
            found = true;
        }
        found
    }

    pub(crate) fn formatting_arguments(
        &self,
    ) -> impl Iterator<Item = (whippy_evidence::FormattingTrait, ast::Expr)> + '_ {
        self.template.placeholders.iter().filter_map(|placeholder| {
            let formatting = placeholder.formatting?;
            let Value::Argument(index) = &placeholder.value else {
                return None;
            };
            Some((formatting, self.expression(*index)?))
        })
    }

    pub(crate) fn formatting_borrow_arguments(
        &self,
    ) -> impl Iterator<Item = (whippy_evidence::FormattingTrait, ast::Expr)> + '_ {
        self.template.placeholders.iter().flat_map(|placeholder| {
            let value = match &placeholder.value {
                Value::Argument(index) => Some(*index),
                _ => None,
            };
            value
                .into_iter()
                .chain(placeholder.format_counts.iter().copied())
                .filter_map(|index| Some((placeholder.formatting?, self.expression(index)?)))
        })
    }
}

pub(crate) fn question(range: TextRange, want: Want) -> Ask {
    Ask {
        span: crate::span(range),
        want,
    }
}

pub(crate) fn unparenthesized(mut expression: ast::Expr) -> ast::Expr {
    while let ast::Expr::ParenExpr(parentheses) = &expression {
        let Some(inner) = parentheses.expr() else {
            break;
        };
        expression = inner;
    }
    expression
}

pub(crate) fn begins_macro(expr: &ast::Expr, name: &str) -> bool {
    let ast::Expr::MacroExpr(expr) = expr else {
        return false;
    };
    expr.macro_call()
        .and_then(|call| call.path())
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
        .is_some_and(|spelling| spelling.text() == name)
}

pub(crate) fn delim_is_paren(call: &ast::MacroCall) -> bool {
    call.token_tree()
        .and_then(|tree| tree.syntax().first_token())
        .is_some_and(|token| token.kind() == SyntaxKind::L_PAREN)
}
