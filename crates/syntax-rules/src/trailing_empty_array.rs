//! Zero-length last fields in written structs with the default representation.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Constant, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::trailing_empty_array",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub enum Length {
    Literal(Candidate),
    Expression(ArrayLength),
}

pub struct ArrayLength {
    pub range: TextRange,
    length: Span,
}

impl ArrayLength {
    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.length,
            want: Want::Constant,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.constant(self.length) == Some(Constant::Integer(0))).then(|| candidate(self.range))
    }
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Length> {
    if !ast::Struct::can_cast(node.kind()) {
        return None;
    }
    let structure = ast::Struct::cast(node.clone())?;
    if structure
        .attrs()
        .any(|attr| matches!(attr.simple_name().as_deref(), Some("repr" | "cfg_attr")))
    {
        return None;
    }
    let field_type = match structure.field_list()? {
        ast::FieldList::RecordFieldList(fields) => {
            let last = fields.fields().last()?;
            (!crate::has_cfg_attribute(last.syntax()))
                .then(|| last.ty())
                .flatten()?
        },
        ast::FieldList::TupleFieldList(fields) => {
            let last = fields.fields().last()?;
            (!crate::has_cfg_attribute(last.syntax()))
                .then(|| last.ty())
                .flatten()?
        },
    };
    let ast::Type::ArrayType(array) = field_type else {
        return None;
    };
    if in_test(node) {
        return None;
    }
    let mut length = array.const_arg()?.expr()?;
    while let ast::Expr::ParenExpr(parens) = length {
        length = parens.expr()?;
    }
    let range = crate::item_span(node)?;
    if let ast::Expr::Literal(literal) = &length
        && matches!(literal.kind(), ast::LiteralKind::IntNumber(number) if zero_digits(&number))
    {
        return Some(Length::Literal(candidate(range)));
    }
    let direct_call = matches!(&length, ast::Expr::CallExpr(call)
        if matches!(call.expr(), Some(ast::Expr::PathExpr(_))));
    if !direct_call && !matches!(length, ast::Expr::PathExpr(_) | ast::Expr::BinExpr(_)) {
        return None;
    }
    let length = length.syntax().text_range();
    Some(Length::Expression(ArrayLength {
        range,
        length: Span {
            start: length.start().into(),
            end: length.end().into(),
        },
    }))
}

fn candidate(range: TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "trailing zero-sized array in a struct which is not marked with a `repr` attribute",
    }
}

fn zero_digits(number: &ast::IntNumber) -> bool {
    let (_, digits, suffix) = number.split_into_parts();
    (suffix.is_empty() || suffix == "usize")
        && digits.contains('0')
        && digits.bytes().all(|digit| matches!(digit, b'0' | b'_'))
}

fn in_test(node: &SyntaxNode) -> bool {
    node.ancestors().skip(1).any(|ancestor| {
        if let Some(function) = ast::Fn::cast(ancestor.clone()) {
            function
                .attrs()
                .any(|attr| attr.simple_name().as_deref() == Some("test"))
        } else if let Some(module) = ast::Module::cast(ancestor) {
            module.attrs().any(|attr| crate::is_test_cfg(&attr))
        } else {
            false
        }
    })
}

#[cfg(test)]
#[path = "tests/trailing_empty_array.rs"]
mod tests;
