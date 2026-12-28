use crate::{ask, code_range, evaluation::Evaluation};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_lossless",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Cast {
    pub range: TextRange,
    expression: TextRange,
    operand: TextRange,
    context: Evaluation,
    has_macro_tokens: bool,
    operand_kind: CastOperand,
}

#[derive(Clone, Copy)]
enum CastOperand {
    Path,
    PossibleEnum,
    Other,
}

/// A direct parameter names an enum value at most. A block-local import
/// can shadow it, so leave those paths to the resolver.
fn parameter(path: &ast::PathExpr) -> bool {
    let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
        return false;
    };
    let name = name.text();
    if name == "self" {
        return true;
    }
    let Some(function) = path.syntax().ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    let Some(params) = function.param_list() else {
        return false;
    };
    if !params.params().any(|param| {
        let Some(ast::Pat::IdentPat(binding)) = param.pat() else {
            return false;
        };
        binding.name().is_some_and(|ident| ident.text() == name)
    }) {
        return false;
    }
    !path
        .syntax()
        .ancestors()
        .take_while(|node| node != function.syntax())
        .filter_map(ast::StmtList::cast)
        .any(|scope| {
            scope
                .statements()
                .any(|stmt| matches!(stmt, ast::Stmt::Item(ast::Item::Use(_))))
        })
}

impl Cast {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let cast = ast::CastExpr::cast(node.clone())?;
        let operand = cast.expr()?;
        let mut ungrouped = operand.clone();
        while let ast::Expr::ParenExpr(paren) = ungrouped {
            ungrouped = paren.expr()?;
        }
        let operand_kind = if let ast::Expr::PathExpr(path) = &ungrouped {
            if parameter(path) {
                CastOperand::PossibleEnum
            } else {
                CastOperand::Path
            }
        } else if matches!(ungrouped, ast::Expr::Literal(_) | ast::Expr::CastExpr(_)) {
            CastOperand::Other
        } else {
            CastOperand::PossibleEnum
        };
        let context = Evaluation::of(node);
        Some(Self {
            range: code_range(node),
            expression: node.text_range(),
            operand: operand.syntax().text_range(),
            operand_kind,
            context,
            has_macro_tokens: node
                .descendants()
                .any(|descendant| ast::MacroCall::can_cast(descendant.kind())),
        })
    }

    #[must_use]
    pub fn is_runtime(&self) -> bool {
        matches!(self.context, Evaluation::Runtime)
    }

    #[must_use]
    pub fn has_macro_tokens(&self) -> bool {
        self.has_macro_tokens
    }

    pub(crate) fn has_path_operand(&self) -> bool {
        matches!(self.operand_kind, CastOperand::Path)
    }

    pub(crate) fn may_have_enum_operand(&self) -> bool {
        !matches!(self.operand_kind, CastOperand::Other)
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 2] {
        [
            ask(self.operand, Want::Type),
            ask(self.expression, Want::Type),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.is_runtime() {
            return None;
        }
        let [operand, expression] = self.asks();
        widening(
            self.range,
            facts.type_of(operand.span)?,
            facts.type_of(expression.span)?,
        )
    }
}

#[must_use]
pub fn expanded(range: TextRange, cast: &whippy_evidence::TemplateCast) -> Option<Candidate> {
    widening(range, &cast.source, &cast.target)
}

fn widening(range: TextRange, source: &Type, target: &Type) -> Option<Candidate> {
    let (from_sign, from_bits) = fixed_integer(source)?;
    let (to_sign, to_bits) = fixed_integer(target)?;
    (from_bits < to_bits && (from_sign == Signedness::Unsigned || to_sign == Signedness::Signed))
        .then_some(Candidate {
            lint: &LINT,
            range,
            message: "lossless cast between integer types",
        })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signedness {
    Signed,
    Unsigned,
}

pub(crate) fn fixed_integer(ty: &Type) -> Option<(Signedness, u8)> {
    let Type::Integer(name) = ty else {
        return None;
    };
    use Signedness::{Signed, Unsigned};
    Some(match name.as_str() {
        "i8" => (Signed, 8),
        "i16" => (Signed, 16),
        "i32" => (Signed, 32),
        "i64" => (Signed, 64),
        "i128" => (Signed, 128),
        "u8" => (Unsigned, 8),
        "u16" => (Unsigned, 16),
        "u32" => (Unsigned, 32),
        "u64" => (Unsigned, 64),
        "u128" => (Unsigned, 128),
        _ => return None,
    })
}

pub(crate) enum IntegerWidth {
    Pointer,
    Fixed(u8),
}

pub(crate) fn integer_width(ty: &Type) -> Option<(Signedness, IntegerWidth)> {
    if let Type::Integer(name) = ty {
        match name.as_str() {
            "isize" => return Some((Signedness::Signed, IntegerWidth::Pointer)),
            "usize" => return Some((Signedness::Unsigned, IntegerWidth::Pointer)),
            _ => {},
        }
    }
    fixed_integer(ty).map(|(sign, width)| (sign, IntegerWidth::Fixed(width)))
}
