//! Find exact promotions between stable Duration constructor units.
use crate::{
    ask, code_range,
    extraction::ungroup,
    option_transform::one,
    written_msrv::{self, Msrv},
};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Definition, Facts, Origin, Owner, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::duration_suboptimal_units",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
enum Unit {
    Nanos,
    Micros,
    Millis,
    Seconds,
    Minutes,
    Hours,
}

impl Unit {
    fn constructor(self) -> &'static str {
        match self {
            Self::Nanos => "from_nanos",
            Self::Micros => "from_micros",
            Self::Millis => "from_millis",
            Self::Seconds => "from_secs",
            Self::Minutes => "from_mins",
            Self::Hours => "from_hours",
        }
    }

    fn next(self) -> Option<(Self, u64, (u64, u64))> {
        Some(match self {
            Self::Nanos => (Self::Micros, 1_000, (1, 27)),
            Self::Micros => (Self::Millis, 1_000, (1, 3)),
            Self::Millis => (Self::Seconds, 1_000, (1, 3)),
            Self::Seconds => (Self::Minutes, 60, (1, 91)),
            Self::Minutes => (Self::Hours, 60, (1, 91)),
            Self::Hours => return None,
        })
    }
}

pub struct Site {
    pub range: TextRange,
    call: TextRange,
    argument: TextRange,
    unit: Unit,
    written: Msrv,
    literal: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(callee) = ungroup(call.expr()?)? else {
            return None;
        };
        let path = callee.path()?;
        path.qualifier()?;
        let name = path.segment()?.name_ref()?;
        let unit = match name.text() {
            "from_nanos" => Unit::Nanos,
            "from_micros" => Unit::Micros,
            "from_millis" => Unit::Millis,
            "from_secs" => Unit::Seconds,
            "from_mins" => Unit::Minutes,
            _ => return None,
        };
        let argument = one(&call)?;
        if argument.syntax().descendants().any(|descendant| {
            ast::PathExpr::can_cast(descendant.kind())
                || ast::MacroExpr::can_cast(descendant.kind())
        }) {
            return None;
        }
        Some(Self {
            range: code_range(node),
            call: node.text_range(),
            argument: argument.syntax().text_range(),
            unit,
            written: written_msrv::inherited(node)?,
            literal: matches!(argument, ast::Expr::Literal(_)),
        })
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 3] {
        [
            ask(self.call, Want::Definition),
            ask(self.argument, Want::Type),
            ask(self.argument, Want::DirectConstant),
        ]
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        let [constructor, arg_type, constant] = self.asks();
        if !matches!(facts.definition(constructor.span),
            Some(Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, name })
            if path == "time::Duration" && name == self.unit.constructor())
            || !matches!(facts.type_of(arg_type.span), Some(Type::Integer(name)) if name == "u64")
        {
            return None;
        }
        let Some(Answer::Constant(Constant::Integer(value))) =
            facts.answer(constant.span, constant.want)
        else {
            return None;
        };
        let Ok(mut value) = u64::try_from(*value) else {
            return None;
        };
        if value == 0 {
            return None;
        }
        let version = match self.written {
            Msrv::Explicit(major, minor) => Some((u64::from(major), u64::from(minor))),
            Msrv::Unspecified => match configured {
                Some(text) => {
                    let (major, minor) = written_msrv::parse(text)?;
                    Some((u64::from(major), u64::from(minor)))
                },
                None => manifest,
            },
        };
        let mut unit = self.unit;
        let mut promoted = false;
        while let Some((larger, factor, required)) = unit.next() {
            if version.is_some_and(|version| version < required) || value % factor != 0 {
                break;
            }
            value /= factor;
            unit = larger;
            promoted = true;
        }
        (promoted && (!self.literal || value > 10)).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "constructing a `Duration` using a smaller unit when a larger unit would be more readable",
        })
    }
}
