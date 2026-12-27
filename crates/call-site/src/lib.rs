use ra_ap_syntax::{
    ast::{self, HasArgList},
    SyntaxNode, AstNode,
};

pub enum Invocation {
    Dot(ast::MethodCallExpr),
    Qualified { path: ast::Path, first: ast::Expr },
}
pub struct CallSite {
    pub name: ast::NameRef,
    pub invocation: Invocation,
}

impl CallSite {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if ast::MethodCallExpr::can_cast(node.kind()) {
            let call = ast::MethodCallExpr::cast(node.clone())?;
            return Some(Self {
                name: call.name_ref()?,
                invocation: Invocation::Dot(call),
            });
        }
        if !ast::CallExpr::can_cast(node.kind()) {
            return None;
        }
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(expr) = call.expr()? else {
            return None;
        };
        let path = expr.path()?;
        path.qualifier()?;
        let name = path.segment()?.name_ref()?;
        if !matches!(
            name.text(),
            "unwrap" | "expect" | "unwrap_err" | "expect_err"
        ) {
            return None;
        }
        let first = call.arg_list()?.args().next()?;
        Some(Self {
            name,
            invocation: Invocation::Qualified { path, first },
        })
    }
}
