use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList, ast::HasGenericArgs};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_bits",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    function: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::BinExpr::cast(node.clone())?;
        if expression.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Mul) {
            return None;
        }
        let left = expression.lhs()?;
        let right = expression.rhs()?;
        let (function, factor) = match (size_of(&left), size_of(&right)) {
            (Some(function), None) => (function, &right),
            (None, Some(function)) => (function, &left),
            _ => return None,
        };
        let ast::Expr::Literal(literal) = factor else {
            return None;
        };
        let ast::LiteralKind::IntNumber(number) = literal.kind() else {
            return None;
        };
        let Ok(value) = number.value() else {
            return None;
        };
        if value != 8
            || node
                .descendants()
                .any(|child| ast::MacroCall::can_cast(child.kind()))
        {
            return None;
        }
        Some(Self {
            range: crate::item_span(&crate::literal_spelling::grouped(node))?,
            function: crate::range_context::ask(function, Want::StandardItem(StandardItem::SizeOf)),
        })
    }

    #[must_use]
    pub fn ask(self) -> Ask {
        self.function
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.function.span, self.function.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "usage of `size_of::<T>()` to obtain the size of `T` in bits",
            })
    }
}

fn size_of(expression: &ast::Expr) -> Option<TextRange> {
    let ast::Expr::CallExpr(call) = expression else {
        return None;
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::PathExpr(path_expression) = call.expr()? else {
        return None;
    };
    let path = path_expression.path()?;
    let segment = path.segment()?;
    if segment.name_ref()?.text() != "size_of" || path.qualifier().is_some() {
        return None;
    }
    let generic = segment.generic_arg_list()?;
    let mut arguments = generic.generic_args();
    let ast::GenericArg::TypeArg(type_argument) = arguments.next()? else {
        return None;
    };
    if arguments.next().is_some() {
        return None;
    }
    let ast::Type::PathType(ty) = type_argument.ty()? else {
        return None;
    };
    let ty_path = ty.path()?;
    if ty_path.qualifier().is_some()
        || !matches!(
            ty_path.segment()?.name_ref()?.text(),
            "u8" | "u16"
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
    {
        return None;
    }
    Some(path_expression.syntax().text_range())
}

#[cfg(test)]
#[path = "tests/manual_bits.rs"]
mod tests;
