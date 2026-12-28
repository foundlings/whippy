use crate::{ask, code_range, evaluation::Evaluation};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasGenericArgs, HasName},
};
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
    same_type_range: TextRange,
    expression: TextRange,
    operand: TextRange,
    context: Evaluation,
    has_macro_tokens: bool,
    operand_kind: CastOperand,
    target_primitive: Option<&'static str>,
    abs_method: bool,
    same_type_source: bool,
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
        let target_primitive = cast.ty().and_then(|ty| {
            let ast::Type::PathType(path) = ty else {
                return None;
            };
            let path = path.path()?;
            if path.qualifier().is_some() || path.segment()?.generic_arg_list().is_some() {
                return None;
            }
            match path.segment()?.name_ref()?.text() {
                "i8" => Some("i8"),
                "i16" => Some("i16"),
                "i32" => Some("i32"),
                "i64" => Some("i64"),
                "i128" => Some("i128"),
                "isize" => Some("isize"),
                "u8" => Some("u8"),
                "u16" => Some("u16"),
                "u32" => Some("u32"),
                "u64" => Some("u64"),
                "u128" => Some("u128"),
                "usize" => Some("usize"),
                "f32" => Some("f32"),
                "f64" => Some("f64"),
                _ => None,
            }
        });
        let abs_method = matches!(&operand, ast::Expr::MethodCallExpr(method)
            if method.name_ref().is_some_and(|name| name.text() == "abs")
                && method.arg_list().is_some_and(|args| args.args().next().is_none()));
        let same_type_source = direct_same_type_source(&operand);
        let mut same_type_range = node.text_range();
        let mut parent = cast.syntax().parent();
        while let Some(paren) = parent.and_then(ast::ParenExpr::cast) {
            same_type_range = code_range(paren.syntax());
            parent = paren.syntax().parent();
        }
        let context = Evaluation::of(node);
        Some(Self {
            range: code_range(node),
            same_type_range,
            expression: node.text_range(),
            operand: operand.syntax().text_range(),
            operand_kind,
            context,
            has_macro_tokens: node
                .descendants()
                .any(|descendant| ast::MacroCall::can_cast(descendant.kind())),
            target_primitive,
            abs_method,
            same_type_source,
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

    #[must_use]
    pub fn target_primitive(&self) -> Option<&'static str> {
        self.target_primitive
    }

    #[must_use]
    pub fn is_abs_method(&self) -> bool {
        self.abs_method
    }

    #[must_use]
    pub fn is_same_type_source_safe(&self) -> bool {
        self.same_type_source
    }

    #[must_use]
    pub fn same_type_range(&self) -> TextRange {
        self.same_type_range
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

fn direct_same_type_source(expression: &ast::Expr) -> bool {
    let mut source = expression.clone();
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Unsupported written cast sources cannot prove an equivalent conversion"
        )]
        match source {
            ast::Expr::ParenExpr(paren) => {
                let Some(inner) = paren.expr() else {
                    return false;
                };
                source = inner;
            },
            ast::Expr::Literal(_) | ast::Expr::CastExpr(_) => return true,
            ast::Expr::PrefixExpr(prefix) => {
                let Some(inner) = prefix.expr() else {
                    return false;
                };
                if matches!(inner, ast::Expr::Literal(_) | ast::Expr::CastExpr(_)) {
                    source = inner;
                } else {
                    return false;
                }
            },
            ast::Expr::CallExpr(call) => {
                let Some(ast::Expr::PathExpr(function)) = call.expr() else {
                    return false;
                };
                return function
                    .path()
                    .is_some_and(|path| path.qualifier().is_none());
            },
            _ => return false,
        }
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
