use crate::code_range;
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasLoopBody, HasName},
};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_slice_fill",
    groups: &["clippy::style", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(loop_: &ast::ForExpr) -> Option<Self> {
        let ast::Pat::IdentPat(binding) = loop_.pat()? else {
            return None;
        };
        let binding_name = binding.name()?;
        let ast::Expr::PathExpr(iterable) = loop_.iterable()? else {
            return None;
        };
        let iterable_name = iterable.path()?.as_single_name_ref()?;
        if !mutable_primitive_slice_parameter(loop_, iterable_name.text()) {
            return None;
        }
        let block = loop_.loop_body()?;
        let statements = block.stmt_list()?.statements().collect::<Vec<_>>();
        let [ast::Stmt::ExprStmt(statement)] = statements.as_slice() else {
            return None;
        };
        let ast::Expr::BinExpr(assignment) = statement.expr()? else {
            return None;
        };
        if assignment.op_kind() != Some(ast::BinaryOp::Assignment { op: None })
            || !literal_fill_value(&assignment.rhs()?)
        {
            return None;
        }
        let ast::Expr::PrefixExpr(dereference) = assignment.lhs()? else {
            return None;
        };
        if dereference
            .op_token()
            .is_none_or(|token| token.text() != "*")
            || !matches!(dereference.expr()?, ast::Expr::PathExpr(path)
                if path.path()?.as_single_name_ref().is_some_and(|name| name.text() == binding_name.text()))
        {
            return None;
        }
        Some(Self {
            range: code_range(loop_.syntax()),
        })
    }

    #[must_use]
    pub fn candidate(&self) -> Candidate {
        Candidate {
            lint: &LINT,
            range: self.range,
            message: "manually filling a slice",
        }
    }
}

fn mutable_primitive_slice_parameter(loop_: &ast::ForExpr, wanted: &str) -> bool {
    let Some(function) = loop_.syntax().ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    function
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .any(|parameter| {
            let Some(ast::Pat::IdentPat(binding)) = parameter.pat() else {
                return false;
            };
            if !binding.name().is_some_and(|name| name.text() == wanted) {
                return false;
            }
            let Some(ast::Type::RefType(reference)) = parameter.ty() else {
                return false;
            };
            if reference.mut_token().is_none() {
                return false;
            }
            matches!(
                reference.ty(),
                Some(ast::Type::ArrayType(_) | ast::Type::SliceType(_))
            ) && reference.ty().is_some_and(|ty| primitive_element(&ty))
        })
}

fn primitive_element(ty: &ast::Type) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only written array and slice types expose an element here"
    )]
    let inner = match ty {
        ast::Type::ArrayType(array) => array.ty(),
        ast::Type::SliceType(slice) => slice.ty(),
        _ => return false,
    };
    let Some(ast::Type::PathType(path)) = inner else {
        return false;
    };
    path.path()
        .and_then(|path| path.as_single_name_ref())
        .is_some_and(|name| {
            matches!(
                name.text(),
                "bool"
                    | "char"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "u128"
                    | "usize"
                    | "i8"
                    | "i16"
                    | "i32"
                    | "i64"
                    | "i128"
                    | "isize"
            )
        })
}

fn literal_fill_value(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::Literal(literal)
        if matches!(literal.kind(), ast::LiteralKind::IntNumber(_)
            | ast::LiteralKind::FloatNumber(_)
            | ast::LiteralKind::Bool(_)
            | ast::LiteralKind::Char(_)))
}

#[cfg(test)]
#[path = "tests/manual_slice_fill.rs"]
mod tests;
