//! Shared typed evidence for direct initialization and replacement calls.
use ra_ap_syntax::{AstNode, TextRange, ast::{self, HasAttrs}};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Origin, StandardItem, Type, Want};
use whippy_levels::Lint;

pub struct Site {
    pub lint: &'static Lint<'static>,
    pub range: TextRange,
    pub message: &'static str,
    checks: Vec<(Ask, Expected)>,
}

enum Expected {
    Standard,
    UnsafeUninit,
    ValidVecElements,
    BoxType,
    NonPrimitive,
}

impl Site {
    pub(crate) fn new(
        lint: &'static Lint<'static>,
        range: TextRange,
        message: &'static str,
    ) -> Self {
        Self {
            lint,
            range,
            message,
            checks: Vec::new(),
        }
    }
    pub(crate) fn standard(&mut self, range: TextRange, item: StandardItem) {
        self.checks.push((
            crate::ask(range, Want::StandardItem(item)),
            Expected::Standard,
        ));
    }
    pub(crate) fn unsafe_uninit(&mut self, range: TextRange) {
        self.checks
            .push((crate::ask(range, Want::Type), Expected::UnsafeUninit));
    }
    pub(crate) fn valid_vec_elements(&mut self, range: TextRange) {
        self.checks
            .push((crate::ask(range, Want::Type), Expected::ValidVecElements));
    }
    pub(crate) fn box_type(&mut self, range: TextRange) {
        self.checks
            .push((crate::ask(range, Want::Type), Expected::BoxType));
    }
    pub(crate) fn non_primitive(&mut self, range: TextRange) {
        self.checks
            .push((crate::ask(range, Want::Type), Expected::NonPrimitive));
    }
    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.checks.iter().map(|(ask, _)| *ask)
    }
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.checks.iter().all(|(ask, expected)| match expected {
            Expected::Standard => matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true))),
            Expected::NonPrimitive => matches!(facts.answer(ask.span, ask.want), Some(Answer::Type(Type::Adt { .. }))),
            Expected::UnsafeUninit => match facts.answer(ask.span, ask.want) {
                Some(Answer::Type(Type::Integer(_) | Type::Float(_) | Type::Other | Type::Reference(_))) => true,
                Some(Answer::Type(Type::Adt { origin: Origin::Builtin, path, .. })) => matches!(path.as_str(), "string::String" | "vec::Vec" | "option::Option" | "boxed::Box"),
                _ => false,
            },
            Expected::BoxType => match facts.answer(ask.span, ask.want) {
                Some(Answer::Type(Type::Adt { origin: Origin::Builtin, path, .. })) => path == "boxed::Box",
                Some(Answer::Type(Type::Reference(inner))) => matches!(inner.as_ref(), Type::Adt { origin: Origin::Builtin, path, .. } if path == "boxed::Box"),
                _ => false,
            },
            Expected::ValidVecElements => match facts.answer(ask.span, ask.want) {
                Some(Answer::Type(Type::Reference(inner))) => vector_elements_valid(inner),
                Some(Answer::Type(ty)) => vector_elements_valid(ty),
                _ => false,
            },
        }).then_some(Candidate { lint: self.lint, range: self.range, message: self.message })
    }
}

fn vector_elements_valid(ty: &Type) -> bool {
    let Type::Adt {
        origin: Origin::Builtin,
        path,
        arguments,
    } = ty
    else {
        return false;
    };
    path == "vec::Vec"
        && !matches!(arguments.first(), Some(Type::Adt { path, .. }) if path == "mem::maybe_uninit::MaybeUninit")
}

pub(crate) fn supports_msrv(node: &ra_ap_syntax::SyntaxNode, minimum: (u16, u16, u16)) -> bool {
    for function in node.ancestors().filter_map(ast::Fn::cast) {
        for attribute in function.attrs() {
            let Some(meta) = attribute.meta() else { continue };
            let Some(path) = meta.path() else { continue };
            if path.syntax().text() != "clippy::msrv" {
                continue;
            }
            let ast::Meta::KeyValueMeta(value) = meta else {
                return false;
            };
            let Some(ast::Expr::Literal(literal)) = value.expr() else {
                return false;
            };
            let ast::LiteralKind::String(version) = literal.kind() else {
                return false;
            };
            let version = match version.value() {
                Ok(version) => version,
                Err(_) => return false,
            };
            let mut parts = version.split('.');
            let Some(major_part) = parts.next() else {
                return false;
            };
            let major = match major_part.parse::<u16>() {
                Ok(major) => major,
                Err(_) => return false,
            };
            let Some(minor_part) = parts.next() else {
                return false;
            };
            let minor = match minor_part.parse::<u16>() {
                Ok(minor) => minor,
                Err(_) => return false,
            };
            let patch = match parts.next() {
                Some(part) => match part.parse::<u16>() {
                    Ok(patch) => patch,
                    Err(_) => return false,
                },
                None => 0,
            };
            return parts.next().is_none() && (major, minor, patch) >= minimum;
        }
    }
    true
}
