use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mut_from_ref",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

/// Finds an explicitly shared input lifetime repeated on a mutable return.
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let function = ast::Fn::cast(node.clone())?;
    if function.unsafe_token().is_some()
        || !function.body()?.syntax().descendants().any(|child| {
            ast::BlockExpr::cast(child).is_some_and(|block| block.unsafe_token().is_some())
        })
    {
        return None;
    }
    let output = function.ret_type()?.ty()?;
    let ast::Type::RefType(output_ref) = &output else {
        return None;
    };
    if output_ref.mut_token().is_none() {
        return None;
    }
    let output_lifetime = output_ref
        .lifetime()?
        .lifetime_ident_token()?
        .text()
        .to_owned();
    let inputs = function
        .param_list()?
        .params()
        .filter_map(|parameter| parameter.ty());
    let mut shares_input = false;
    let mut blocked = false;
    for ty in inputs {
        for lifetime in ty.syntax().descendants().filter_map(ast::Lifetime::cast) {
            if !lifetime
                .lifetime_ident_token()
                .is_some_and(|token| token.text() == output_lifetime)
            {
                continue;
            }
            let reference = lifetime
                .syntax()
                .ancestors()
                .skip(1)
                .find_map(ast::RefType::cast);
            match reference {
                Some(reference) if reference.mut_token().is_some() => blocked = true,
                Some(_) => shares_input = true,
                None => blocked = true,
            }
        }
    }
    (shares_input && !blocked).then_some(Candidate {
        lint: &LINT,
        range: output.syntax().text_range(),
        message: "mutable borrow from immutable input(s)",
    })
}

#[path = "tests/mut_from_ref.rs"]
#[cfg(test)]
mod tests;
