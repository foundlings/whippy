//! Shared source shapes and evidence for vector allocation and mutation.
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, BinaryOp, HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Constant, Definition, Facts, Origin, Owner, Type, Want};
use whippy_levels::Lint;

pub struct Site {
    pub lint: &'static Lint<'static>,
    pub range: TextRange,
    pub minimum: Option<(u32, u32)>,
    message: &'static str,
    needs: Vec<(Ask, Required)>,
}

pub(crate) enum Required {
    Holds,
    InherentVec,
    Vector,
    FullRange,
    AtMost(i128),
}

impl Site {
    pub(crate) fn new(
        lint: &'static Lint<'static>,
        range: TextRange,
        message: &'static str,
    ) -> Self {
        Self {
            lint,
            range,
            minimum: None,
            message,
            needs: Vec::new(),
        }
    }

    pub(crate) fn require(&mut self, range: TextRange, want: Want, required: Required) {
        self.needs.push((crate::ask(range, want), required));
    }

    pub(crate) fn boolean(&mut self, range: TextRange, want: Want) {
        self.require(range, want, Required::Holds);
    }

    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.needs.iter().map(|(ask, _)| *ask)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.needs.iter().all(|(ask, rule)| {
            let answer = facts.answer(ask.span, ask.want);
            match rule {
                Required::Holds => matches!(answer, Some(Answer::Holds(true))),
                Required::InherentVec => matches!(answer,
                    Some(Answer::Definition(Definition::Method {
                        owner: Owner::Inherent { origin: Origin::Builtin, path }, ..
                    })) if path == "vec::Vec"
                ),
                Required::Vector => matches!(answer, Some(Answer::Type(ty)) if builtin(ty, "vec::Vec")),
                Required::FullRange => matches!(answer, Some(Answer::Type(ty)) if builtin(ty, "ops::range::RangeFull")),
                Required::AtMost(maximum) => matches!(answer, Some(Answer::Constant(Constant::Integer(n))) if n <= maximum),
            }
        }).then_some(Candidate { lint: self.lint, range: self.range, message: self.message })
    }
}

fn builtin(mut ty: &Type, path: &str) -> bool {
    while let Type::Reference(inner) = ty {
        ty = inner;
    }
    matches!(ty, Type::Adt { origin: Origin::Builtin, path: actual, .. } if actual == path)
}

pub(crate) fn integer_literal(expr: &ast::Expr) -> Option<ast::IntNumber> {
    let ast::Expr::Literal(literal) = expr else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    Some(number)
}

pub(crate) fn zero(expr: &ast::Expr) -> bool {
    integer_literal(expr).is_some_and(|number| {
        let (_, digits, _) = number.split_into_parts();
        digits.contains('0') && digits.bytes().all(|digit| matches!(digit, b'0' | b'_'))
    })
}

pub(crate) fn unparen(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

pub(crate) fn method(expr: ast::Expr, name: &str) -> Option<ast::MethodCallExpr> {
    let ast::Expr::MethodCallExpr(call) = unparen(expr)? else {
        return None;
    };
    (call.name_ref()?.text() == name).then_some(call)
}

pub(crate) fn call_name(call: &ast::CallExpr) -> Option<ast::NameRef> {
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    path.path()?.segment()?.name_ref()
}

pub(crate) fn simple_name(expr: &ast::Expr) -> Option<ast::NameRef> {
    let ast::Expr::PathExpr(path) = expr else {
        return None;
    };
    let path = path.path()?;
    path.qualifier()
        .is_none()
        .then(|| path.segment()?.name_ref())
        .flatten()
}

pub(crate) fn vec_macro(node: &SyntaxNode) -> Option<ast::MacroCall> {
    let call = ast::MacroCall::cast(node.clone())?;
    (call.path()?.segment()?.name_ref()?.text() == "vec").then_some(call)
}

pub(crate) fn repeated_call(call: &ast::MacroCall, could_match: impl Fn(&str) -> bool) -> bool {
    let Some(tree) = call.token_tree() else {
        return false;
    };
    let mut elements = tree.syntax().children_with_tokens();
    let mut candidate = false;
    for element in elements
        .by_ref()
        .take_while(|e| e.kind() != SyntaxKind::SEMICOLON)
    {
        if let Some(token) = element.as_token() {
            candidate |= token.kind() == SyntaxKind::IDENT && could_match(token.text());
        } else if let Some(node) = element.as_node() {
            candidate |= node
                .descendants_with_tokens()
                .filter_map(ra_ap_syntax::NodeOrToken::into_token)
                .any(|token| token.kind() == SyntaxKind::IDENT && could_match(token.text()));
        }
    }
    candidate && elements.next().is_some()
}

pub(crate) enum Creation {
    EmptyCall,
    EmptyMacro,
    Default,
    Capacity(ast::Expr),
}

pub struct Initialization {
    binding: String,
    pub(crate) range: TextRange,
    pub(crate) value: TextRange,
    pub(crate) creation: Creation,
    statement: ast::Stmt,
}

impl Initialization {
    fn lower(statement: ast::Stmt) -> Option<Self> {
        let (binding, range, value) = match &statement {
            ast::Stmt::LetStmt(local) => {
                let ast::Pat::IdentPat(binding) = local.pat()? else {
                    return None;
                };
                if binding.mut_token().is_none()
                    || binding.ref_token().is_some()
                    || binding.pat().is_some()
                {
                    return None;
                }
                (
                    binding.name()?.text().to_string(),
                    crate::code_range(local.syntax()),
                    local.initializer()?,
                )
            },
            ast::Stmt::ExprStmt(stmt) => {
                let ast::Expr::BinExpr(assignment) = stmt.expr()? else {
                    return None;
                };
                if assignment.op_kind()? != (BinaryOp::Assignment { op: None }) {
                    return None;
                }
                let receiver = simple_name(&assignment.lhs()?)?;
                // The name reference and binding use the same written spelling.
                let value = unparen(assignment.rhs()?)?;
                return Some(Self {
                    creation: Self::creation(&value)?,
                    binding: receiver.text().to_string(),
                    range: assignment.syntax().text_range(),
                    value: value.syntax().text_range(),
                    statement,
                });
            },
            ast::Stmt::Item(_) => return None,
        };
        let value = unparen(value)?;
        Some(Self {
            creation: Self::creation(&value)?,
            binding,
            range,
            value: value.syntax().text_range(),
            statement,
        })
    }

    fn creation(value: &ast::Expr) -> Option<Creation> {
        match value {
            ast::Expr::CallExpr(call) => {
                let list = call.arg_list()?;
                let mut args = list.args();
                match (call_name(call)?.text(), args.next(), args.next()) {
                    ("new", None, None) => Some(Creation::EmptyCall),
                    ("default", None, None) => Some(Creation::Default),
                    ("with_capacity", Some(len), None) => Some(Creation::Capacity(len)),
                    _ => None,
                }
            },
            ast::Expr::MacroExpr(expr) => {
                let call = vec_macro(expr.macro_call()?.syntax())?;
                (call
                    .token_tree()?
                    .syntax()
                    .children_with_tokens()
                    .filter(|e| !e.kind().is_trivia())
                    .count()
                    == 2)
                    .then_some(Creation::EmptyMacro)
            },
            _ => None,
        }
    }

    pub(crate) fn confirm(&self, site: &mut Site) {
        match self.creation {
            Creation::EmptyMacro | Creation::Default => site.boolean(self.value, Want::EmptyVector),
            Creation::EmptyCall | Creation::Capacity(_) => {
                site.require(self.value, Want::Definition, Required::InherentVec);
            },
        }
    }

    pub(crate) fn following(&self) -> impl Iterator<Item = ast::Expr> {
        self.statement
            .syntax()
            .siblings(ra_ap_syntax::Direction::Next)
            .skip(1)
            .map_while(expr_statement)
    }

    pub(crate) fn call_on_binding(
        &self,
        expr: ast::Expr,
        name: &str,
    ) -> Option<ast::MethodCallExpr> {
        let call = method(expr, name)?;
        self.is_binding(&call.receiver()?).then_some(call)
    }

    pub(crate) fn is_binding(&self, expr: &ast::Expr) -> bool {
        simple_name(expr).is_some_and(|name| name.text() == self.binding.as_str())
    }
}

pub fn initializations(node: &SyntaxNode) -> impl Iterator<Item = Initialization> {
    ast::StmtList::cast(node.clone())
        .into_iter()
        .flat_map(|list| list.statements())
        .filter_map(Initialization::lower)
}

fn expr_statement(node: SyntaxNode) -> Option<ast::Expr> {
    if let Some(stmt) = ast::ExprStmt::cast(node.clone()) {
        stmt.expr()
    } else {
        ast::Expr::cast(node)
    }
}
