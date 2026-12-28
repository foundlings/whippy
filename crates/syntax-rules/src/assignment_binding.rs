//! Lexical evidence for simple by-value local definitions and primitive operands.
use crate::{assignment_syntax::local_name, tail_position::unparenthesized};
use ra_ap_syntax::{AstNode, ast, ast::HasAttrs, ast::HasName};

pub(crate) struct Binding {
    pub(crate) pattern: ast::IdentPat,
    pub(crate) source: BindingSource,
}

pub(crate) enum BindingSource {
    Local(ast::LetStmt),
    Parameter(ast::Param),
}

pub(crate) fn simple_binding(pattern: ast::Pat) -> Option<ast::IdentPat> {
    let ast::Pat::IdentPat(binding) = pattern else {
        return None;
    };
    (binding.ref_token().is_none() && binding.pat().is_none()).then_some(binding)
}

fn matches_name(pattern: &ast::IdentPat, name: &str) -> bool {
    pattern.name().is_some_and(|binding| binding.text() == name)
}

fn mentions(pattern: &ast::Pat, name: &str) -> bool {
    pattern
        .syntax()
        .descendants()
        .filter_map(ast::IdentPat::cast)
        .any(|pattern| matches_name(&pattern, name))
}

pub(crate) fn resolve(expression: &ast::Expr) -> Option<Binding> {
    let name = local_name(expression)?;
    let mut current = expression.syntax().clone();
    loop {
        let parent = current.parent()?;
        if ast::StmtList::can_cast(parent.kind()) {
            for statement in current
                .siblings(ra_ap_syntax::Direction::Prev)
                .skip(1)
                .filter_map(ast::LetStmt::cast)
            {
                let Some(pattern) = statement.pat() else {
                    continue;
                };
                if !mentions(&pattern, &name) {
                    continue;
                }
                if statement.attrs().next().is_some() {
                    return None;
                }
                return Some(Binding {
                    pattern: simple_binding(pattern)?,
                    source: BindingSource::Local(statement),
                });
            }
        } else if let Some(function) = ast::Fn::cast(parent.clone()) {
            return parameters(&function.param_list()?, &name);
        } else if let Some(closure) = ast::ClosureExpr::cast(parent.clone()) {
            return parameters(&closure.param_list()?, &name);
        } else if ast::MatchArm::cast(parent.clone())
            .and_then(|arm| arm.pat())
            .is_some_and(|pattern| mentions(&pattern, &name))
            || ast::ForExpr::cast(parent.clone())
                .and_then(|loop_expr| loop_expr.pat())
                .is_some_and(|pattern| mentions(&pattern, &name))
            || ast::IfExpr::cast(parent.clone())
                .and_then(|branch| branch.condition())
                .is_some_and(|condition| condition_binds(&condition, &name))
            || ast::WhileExpr::cast(parent.clone())
                .and_then(|loop_expr| loop_expr.condition())
                .is_some_and(|condition| condition_binds(&condition, &name))
            || ast::BlockExpr::cast(parent.clone()).is_some_and(|block| {
                block.const_token().is_some()
                    || block.async_token().is_some()
                    || block.gen_token().is_some()
            })
        {
            // The nearest definition is a pattern without a tracked type, or a separate body.
            return None;
        }
        current = parent;
    }
}

fn condition_binds(condition: &ast::Expr, name: &str) -> bool {
    condition
        .syntax()
        .descendants()
        .filter_map(ast::LetExpr::cast)
        .filter_map(|binding| binding.pat())
        .any(|pattern| mentions(&pattern, name))
}

fn parameters(parameters: &ast::ParamList, name: &str) -> Option<Binding> {
    let parameter = parameters
        .params()
        .find(|param| param.pat().is_some_and(|pattern| mentions(&pattern, name)))?;
    Some(Binding {
        pattern: simple_binding(parameter.pat()?)?,
        source: BindingSource::Parameter(parameter),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Primitive {
    Integer,
    Float,
    Bool,
    Char,
}

impl Primitive {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
            | "u128" | "usize" => Self::Integer,
            "f32" | "f64" => Self::Float,
            "bool" => Self::Bool,
            "char" => Self::Char,
            _ => return None,
        })
    }

    pub(crate) fn supports(self, operator: ast::ArithOp) -> bool {
        use ast::ArithOp::{Add, BitAnd, BitOr, BitXor, Div, Mul, Rem, Sub};
        match self {
            Self::Integer => true,
            Self::Float => matches!(operator, Add | Sub | Mul | Div | Rem),
            Self::Bool => matches!(operator, BitAnd | BitOr | BitXor),
            Self::Char => false,
        }
    }
}

impl Binding {
    fn explicit_type(&self) -> Option<ast::Type> {
        match &self.source {
            BindingSource::Local(local) => local.ty(),
            BindingSource::Parameter(parameter) => parameter.ty(),
        }
    }

    pub(crate) fn initializer(&self) -> Option<ast::Expr> {
        let BindingSource::Local(statement) = &self.source else {
            return None;
        };
        unparenthesized(statement.initializer()?)
    }
}

pub(crate) fn primitive(expression: &ast::Expr) -> Option<Primitive> {
    primitive_at(expression, 16)
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Unrecognized syntax cannot prove a primitive operand"
)]
fn primitive_at(expression: &ast::Expr, remaining: u8) -> Option<Primitive> {
    let remaining = remaining.checked_sub(1)?;
    let primitive = |expression: &ast::Expr| primitive_at(expression, remaining);
    let expression = unparenthesized(expression.clone())?;
    match &expression {
        ast::Expr::PathExpr(_) => {
            let binding = resolve(&expression)?;
            if let Some(ty) = binding.explicit_type() {
                primitive_type(&ty)
            } else {
                primitive(&binding.initializer()?)
            }
        },
        ast::Expr::Literal(literal) => Some(match literal.kind() {
            ast::LiteralKind::IntNumber(_) | ast::LiteralKind::Byte(_) => Primitive::Integer,
            ast::LiteralKind::FloatNumber(_) => Primitive::Float,
            ast::LiteralKind::Bool(_) => Primitive::Bool,
            ast::LiteralKind::Char(_) => Primitive::Char,
            _ => return None,
        }),
        ast::Expr::BinExpr(operation) => {
            let ast::BinaryOp::ArithOp(operator) = operation.op_kind()? else {
                return None;
            };
            let kind = primitive(&operation.lhs()?)?;
            (kind.supports(operator) && kind == primitive(&operation.rhs()?)?).then_some(kind)
        },
        ast::Expr::PrefixExpr(prefix) => {
            let operand = unparenthesized(prefix.expr()?)?;
            if prefix.op_kind()? == ast::UnaryOp::Deref {
                let binding = resolve(&operand)?;
                if let Some(ty) = binding.explicit_type() {
                    let ast::Type::RefType(reference) = ty else {
                        return None;
                    };
                    primitive_type(&reference.ty()?)
                } else {
                    let ast::Expr::RefExpr(reference) = binding.initializer()? else {
                        return None;
                    };
                    primitive(&reference.expr()?)
                }
            } else {
                primitive(&operand)
            }
        },
        ast::Expr::CastExpr(cast) => primitive_type(&cast.ty()?),
        ast::Expr::IndexExpr(index) => {
            let root = unparenthesized(index.base()?)?;
            let binding = resolve(&root)?;
            if let Some(ty) = binding.explicit_type() {
                let ty = if let ast::Type::RefType(reference) = ty {
                    reference.ty()?
                } else {
                    ty
                };
                match ty {
                    ast::Type::ArrayType(array) => primitive_type(&array.ty()?),
                    ast::Type::SliceType(slice) => primitive_type(&slice.ty()?),
                    _ => None,
                }
            } else {
                let initializer = binding.initializer()?;
                let initializer = if let ast::Expr::RefExpr(reference) = initializer {
                    unparenthesized(reference.expr()?)?
                } else {
                    initializer
                };
                let ast::Expr::ArrayExpr(array) = initializer else {
                    return None;
                };
                primitive(&array.exprs().next()?)
            }
        },
        _ => None,
    }
}

fn primitive_type(ty: &ast::Type) -> Option<Primitive> {
    Primitive::named(&ty.syntax().text().to_string())
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only built-in array and slice shapes establish indexability"
)]
pub(crate) fn known_index_root(expression: &ast::Expr) -> bool {
    fn is_array(expr: &ast::Expr) -> bool {
        match expr {
            ast::Expr::ArrayExpr(_) => true,
            ast::Expr::RefExpr(reference) => reference
                .expr()
                .and_then(unparenthesized)
                .is_some_and(|inner| matches!(inner, ast::Expr::ArrayExpr(_))),
            _ => false,
        }
    }

    let Some(binding) = resolve(expression) else {
        return false;
    };
    match binding.explicit_type() {
        Some(ast::Type::ArrayType(_) | ast::Type::SliceType(_)) => true,
        Some(ast::Type::RefType(reference)) => {
            matches!(
                reference.ty(),
                Some(ast::Type::ArrayType(_) | ast::Type::SliceType(_))
            )
        },
        Some(_) => false,
        None => binding.initializer().as_ref().is_some_and(is_array),
    }
}
