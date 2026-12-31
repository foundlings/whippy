use ra_ap_syntax::ast::HasName as _;
use crate::ask;
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange, ast, ast::HasArgList, ast::HasGenericArgs,
};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_slice_size_calculation",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    question: whippy_evidence::Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let product = ast::BinExpr::cast(node.clone())?;
        if product.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Mul) {
            return None;
        }
        let left = product.lhs()?;
        let right = product.rhs()?;
        let (receiver, size) = match (
            slice_len(&left),
            size_of(&left),
            slice_len(&right),
            size_of(&right),
        ) {
            (Some(receiver), None, None, Some(size)) | (None, Some(size), Some(receiver), None) => {
                (receiver, size)
            },
            _ => return None,
        };
        if (in_const_context(node) && !crate::written_msrv::supports_at(node, (1, 85)))
            || direct_slice_parameter(node, &receiver).as_deref() != Some(size.element.as_str())
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            question: ask(size.range, Want::StandardItem(StandardItem::SizeOf)),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        self.question
    }

    /// Preserve the direct parameter path. Only ask for extra type information
    /// when the product could join a length and an element size.
    #[must_use]
    pub fn with_bindings(node: &SyntaxNode) -> Option<Self> {
        if let Some(site) = Self::lower(node) {
            return Some(site);
        }
        let product = ast::BinExpr::cast(node.clone())?;
        if product.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Mul) {
            return None;
        }
        let left = product.lhs()?;
        let right = product.rhs()?;
        let possible = |len: &ast::Expr, size: &ast::Expr| {
            (matches!(len, ast::Expr::PathExpr(_)) || slice_len(len).is_some())
                && (matches!(size, ast::Expr::PathExpr(_)) || size_of(size).is_some())
        };
        if !(possible(&left, &right) || possible(&right, &left))
            || (in_const_context(node) && !crate::written_msrv::supports_at(node, (1, 85)))
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            question: ask(node.text_range(), Want::SliceBytes),
        })
    }

    #[must_use]
    pub fn replacement(&self, facts: &Facts) -> Option<String> {
        use whippy_evidence::{Answer, SliceLibrary};
        let Answer::SliceBytes(Some(info)) =
            facts.answer(self.question.span, self.question.want)?
        else {
            return None;
        };
        let library = match info.library {
            SliceLibrary::Std => "std",
            SliceLibrary::Core => "core",
        };
        let prefix = match info.references {
            0 => "&".to_owned(),
            n @ 1..=128 => "*".repeat(usize::try_from(n.checked_sub(1)?).ok()?),
            _ => return None,
        };
        Some(format!(
            "{library}::mem::size_of_val({prefix}{})",
            info.receiver
        ))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.question.span, self.question.want)?,
            whippy_evidence::Answer::Holds(true) | whippy_evidence::Answer::SliceBytes(Some(_))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual slice size calculation",
        })
    }
}

fn in_const_context(node: &SyntaxNode) -> bool {
    node.ancestors().any(|parent| {
        matches!(
            parent.kind(),
            SyntaxKind::CONST
                | SyntaxKind::STATIC
                | SyntaxKind::CONST_ARG
                | SyntaxKind::ARRAY_TYPE
                | SyntaxKind::VARIANT
        ) || ast::Fn::cast(parent.clone()).is_some_and(|function| function.const_token().is_some())
            || ast::BlockExpr::cast(parent.clone())
                .is_some_and(|block| block.const_token().is_some())
            || ast::ClosureExpr::cast(parent.clone())
                .is_some_and(|closure| closure.const_token().is_some())
    })
}

fn slice_len(expression: &ast::Expr) -> Option<ast::Expr> {
    let ast::Expr::MethodCallExpr(call) = expression else {
        return None;
    };
    (call.name_ref()?.text() == "len" && call.arg_list()?.args().next().is_none())
        .then(|| call.receiver())?
}

struct SizeOf {
    range: TextRange,
    element: String,
}

fn size_of(expression: &ast::Expr) -> Option<SizeOf> {
    let ast::Expr::CallExpr(call) = expression else {
        return None;
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    if !path
        .path()?
        .segment()?
        .name_ref()
        .is_some_and(|name| name.text() == "size_of")
    {
        return None;
    }
    let generic = path.path()?.segment()?.generic_arg_list()?;
    let mut arguments = generic.generic_args();
    let ast::GenericArg::TypeArg(element) = arguments.next()? else {
        return None;
    };
    let element = element.ty()?;
    arguments.next().is_none().then(|| SizeOf {
        range: path.syntax().text_range(),
        element: element.syntax().text().to_string(),
    })
}

fn direct_slice_parameter(node: &SyntaxNode, receiver: &ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = receiver else {
        return None;
    };
    let name = path.path().and_then(|path| path.as_single_name_ref())?;
    node.ancestors().find_map(ast::Fn::cast).and_then(|function| {
        function
            .param_list()
            .into_iter()
            .flat_map(|list| list.params())
            .find_map(|parameter| {
                let ast::Type::RefType(reference) = parameter.ty()? else {
                    return None;
                };
                if !matches!(parameter.pat(), Some(ast::Pat::IdentPat(binding)) if binding.name().is_some_and(|binding_name| binding_name.text() == name.text())) {
                    return None;
                }
                let ast::Type::SliceType(slice) = reference.ty()? else {
                    return None;
                };
                Some(slice.ty()?.syntax().text().to_string())
            })
    })
}

#[cfg(test)]
#[path = "tests/manual_slice_size_calculation.rs"]
mod tests;
