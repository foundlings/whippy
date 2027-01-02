use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList, ast::HasGenericArgs};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StandardItem, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_bits",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    function: Ask,
    written_type: Option<Box<str>>,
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
        let (function, written_type, factor) = match (size_of(&left), size_of(&right)) {
            (Some((function, written_type)), None) => (function, written_type, &right),
            (None, Some((function, written_type))) => (function, written_type, &left),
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
        let editable = direct_statement(&expression) || direct_let_initializer(&expression);
        Some(Self {
            range: crate::item_span(&crate::literal_spelling::grouped(node))?,
            function: crate::range_context::ask(
                function,
                Want::StandardItem(StandardItem::IntegerSizeOf),
            ),
            written_type: editable.then(|| written_type.text().to_string().into_boxed_str()),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        self.function
    }

    #[must_use]
    pub fn replacement(&self) -> Option<String> {
        self.written_type
            .as_deref()
            .map(|name| format!("{name}::BITS as usize"))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.function.span, self.function.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "usage of `size_of::<T>()` to obtain the size of `T` in bits",
            })
    }
}

fn size_of(expression: &ast::Expr) -> Option<(TextRange, ast::NameRef)> {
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
    let ty_segment = ty_path.segment()?;
    if ty_path.qualifier().is_some() || ty_segment.generic_arg_list().is_some() {
        return None;
    }
    let written_type = ty_path.as_single_name_ref()?;
    Some((path_expression.syntax().text_range(), written_type))
}

fn direct_statement(expression: &ast::BinExpr) -> bool {
    let Some(parent) = expression.syntax().parent() else {
        return false;
    };
    ast::ExprStmt::cast(parent).is_some_and(|statement| {
        statement
            .expr()
            .is_some_and(|expr| expr.syntax() == expression.syntax())
    })
}

fn direct_let_initializer(expression: &ast::BinExpr) -> bool {
    let Some(parent) = expression.syntax().parent() else {
        return false;
    };
    let Some(let_statement) = ast::LetStmt::cast(parent) else {
        return false;
    };
    let_statement
        .initializer()
        .is_some_and(|initializer| initializer.syntax() == expression.syntax())
}

#[cfg(test)]
#[path = "tests/manual_bits.rs"]
mod tests;
