use crate::{
    extraction::ungroup,
    option_transform::{Container, Proof, Site, closure, constructor, one, path},
};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::bind_instead_of_map",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

/// Tail positions in straightforward branches, with no early exit in the body.
fn constructors(expression: ast::Expr, paths: &mut Vec<ast::PathExpr>) -> Option<()> {
    let expression = ungroup(expression)?;
    if let ast::Expr::BlockExpr(block) = expression {
        if block.modifier().is_some() || block.label().is_some() {
            return None;
        }
        return constructors(block.stmt_list()?.tail_expr()?, paths);
    }
    if let ast::Expr::IfExpr(branch) = expression {
        constructors(branch.then_branch()?.into(), paths)?;
        let other = match branch.else_branch()? {
            ast::ElseBranch::Block(block) => block.into(),
            ast::ElseBranch::IfExpr(chain) => chain.into(),
        };
        return constructors(other, paths);
    }
    if let ast::Expr::MatchExpr(branch) = expression {
        let mut arms = branch.match_arm_list()?.arms().peekable();
        arms.peek()?;
        for arm in arms {
            constructors(arm.expr()?, paths)?;
        }
        return Some(());
    }
    paths.push(constructor(expression)?);
    Some(())
}

fn lower_inner(call: &ast::MethodCallExpr) -> Option<impl Iterator<Item = Site> + use<>> {
    let name = call.name_ref()?;
    let combinations = match name.text() {
        "and_then" => [
            (Container::Option, StandardItem::OptionSome),
            (Container::Result, StandardItem::ResultOk),
        ]
        .as_slice(),
        "or_else" => [(Container::Result, StandardItem::ResultErr)].as_slice(),
        _ => return None,
    };
    let mapping = one(call)?;
    let mut paths = Vec::new();
    if let Some(ctor) = path(mapping.clone()) {
        paths.push(ctor);
    } else {
        let (_, body) = closure(mapping)?;
        if body.syntax().descendants().any(|node| {
            ast::ReturnExpr::can_cast(node.kind())
                || ast::TryExpr::can_cast(node.kind())
                || ast::MacroCall::can_cast(node.kind())
        }) {
            return None;
        }
        constructors(body, &mut paths)?;
    }

    let receiver = call.receiver()?;
    let range = call.syntax().clone();
    let call = call.clone();
    Some(combinations.iter().map(move |&(owner, variant)| {
        let proof = [
            Proof::method(&call, owner),
            Proof::unadjusted(&receiver, owner),
        ]
        .into_iter()
        .chain(paths.iter().map(|path| Proof::item(path, variant)));
        Site::new(
            &range,
            &LINT,
            "binding only to wrap a value in the same variant",
            proof,
        )
    }))
}

pub fn lower(call: &ast::MethodCallExpr) -> impl Iterator<Item = Site> + use<> {
    lower_inner(call).into_iter().flatten()
}

#[cfg(test)]
#[path = "tests/bind_instead_of_map.rs"]
mod tests;
