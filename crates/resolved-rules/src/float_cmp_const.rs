use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Definition, Facts, Item, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::float_cmp_const",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[derive(Clone)]
pub struct Comparison {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
    operator: &'static str,
    replacement: String,
}

impl Comparison {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let comparison = ast::BinExpr::cast(node.clone())?;
        if node.ancestors().find_map(ast::Fn::cast).and_then(|function| function.name()).is_some_and(|name| {
            let name = name.text();
            name == "eq" || name == "ne" || name == "is_nan" || name.starts_with("eq_") || name.ends_with("_eq")
        }) {
            return None;
        }
        let operator = match comparison.op_kind()? {
            ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated: false }) => "<",
            ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated: true }) => ">",
            _ => return None,
        };
        let left = comparison.lhs()?;
        let right = comparison.rhs()?;
        if !named_float_constant(&left) && !named_float_constant(&right) {
            return None;
        }
        let left_text = left.syntax().text().to_string();
        let right_text = right.syntax().text().to_string();
        Some(Self {
            range: comparison.syntax().text_range(),
            left: left.syntax().text_range(),
            right: right.syntax().text_range(),
            operator,
            replacement: format!("({left_text} - {right_text}).abs() {operator} error_margin"),
        })
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 4] {
        [
            crate::ask(self.left, Want::Type),
            crate::ask(self.right, Want::Type),
            crate::ask(self.left, Want::Definition),
            crate::ask(self.right, Want::Definition),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, &str)> {
        let [left_type, right_type, left_def, right_def] = self.asks();
        let float = facts.type_of(left_type.span)?;
        if !matches!(float, Type::Float(name) if matches!(name.as_str(), "f32" | "f64"))
            || facts.type_of(right_type.span) != Some(float)
        {
            return None;
        }
        let named = |ask: Ask| {
            facts.answer(ask.span, ask.want)
                == Some(&Answer::Definition(Definition::Item(Item::Value)))
        };
        (named(left_def) || named(right_def)).then_some((Candidate {
            lint: &LINT,
            range: self.range,
            message: "strict comparison of `f32` or `f64` constant",
        }, self.replacement.as_str()))
    }
}

fn named_float_constant(expression: &ast::Expr) -> bool {
    let ast::Expr::PathExpr(path) = expression else {
        return false;
    };
    let Some(name) = path.path().and_then(|path| path.segment()).and_then(|segment| segment.name_ref()) else {
        return false;
    };
    !matches!(name.text(), "ZERO" | "INFINITY" | "NEG_INFINITY")
}
