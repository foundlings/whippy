use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "c_void_returns",
    groups: &[],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    is_extern: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let path = ast::PathType::cast(node.clone())?;
        let parent = node.ancestors().nth(1)?;
        if !ast::RetType::can_cast(parent.kind()) {
            return None;
        }
        let result = ast::RetType::cast(parent.clone())?;
        if result.ty().is_none_or(|ty| ty.syntax() != node) {
            return None;
        }
        let owner = parent.parent()?;
        let is_extern = if ast::Fn::can_cast(owner.kind()) {
            let function = ast::Fn::cast(owner.clone())?;
            let associated = owner.ancestors().any(|ancestor| {
                ast::Trait::can_cast(ancestor.kind()) || ast::Impl::can_cast(ancestor.kind())
            });
            let foreign = owner
                .ancestors()
                .any(|ancestor| ast::ExternBlock::can_cast(ancestor.kind()));
            if associated || function.body().is_none() && !foreign {
                return None;
            }
            function.abi().is_some_and(non_rust_abi) || foreign
        } else if ast::FnPtrType::can_cast(owner.kind()) {
            owner
                .children()
                .find_map(ast::Abi::cast)
                .is_some_and(non_rust_abi)
        } else {
            return None;
        };
        if node.ancestors().any(|ancestor| {
            ast::MacroCall::can_cast(ancestor.kind()) || ast::MacroRules::can_cast(ancestor.kind())
        }) {
            return None;
        }
        Some(Self {
            range: path.syntax().text_range(),
            is_extern,
        })
    }

    #[must_use]
    pub fn question(self) -> Ask {
        crate::ask(self.range, Want::BuiltinTypePath)
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        facts
            .listed_for(self.question())
            .is_some_and(|path| matches!(path, "core::ffi::c_void" | "std::ffi::c_void"))
            .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: if self.is_extern {
                "declarations returning `c_void` are not compatible with C functions returning `void`"
            } else {
                "`c_void` should not be used as a return type"
            },
        })
    }
}

fn non_rust_abi(abi: ast::Abi) -> bool {
    abi.abi_string()
        .is_none_or(|text| text.syntax().text() != "\"Rust\"")
}

#[cfg(test)]
#[path = "tests/c_void_returns.rs"]
mod tests;
