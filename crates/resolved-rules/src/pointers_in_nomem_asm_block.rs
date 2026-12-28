use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::PointerCheck;
use whippy_levels::{Level, Lint};

use crate::pointer_site::Site;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::pointers_in_nomem_asm_block",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Vec<Site> {
    let Some(asm) = ast::AsmExpr::cast(node.clone()) else {
        return Vec::new();
    };
    let no_memory = asm.asm_pieces().any(|piece| match piece {
        ast::AsmPiece::AsmOptions(options) => options
            .asm_options()
            .any(|option| option.nomem_token().is_some()),
        ast::AsmPiece::AsmOperandNamed(_) | ast::AsmPiece::AsmClobberAbi(_) => false,
    });
    if !no_memory {
        return Vec::new();
    }
    asm.syntax()
        .descendants()
        .filter_map(ast::AsmRegOperand::cast)
        .filter_map(|operand| {
            let direction = operand.asm_dir_spec()?;
            if direction.in_token().is_none()
                && direction.inout_token().is_none()
                && direction.inlateout_token().is_none()
            {
                return None;
            }
            let expression = operand.asm_operand_expr()?.in_expr()?;
            let report = operand
                .syntax()
                .parent()
                .and_then(ast::AsmOperandNamed::cast)
                .map_or_else(|| operand.syntax().clone(), |named| named.syntax().clone());
            Some(Site::new(
                expression.syntax(),
                &report,
                PointerCheck::AnyPointerOperand,
                &LINT,
                "passing a pointer to a nomem asm block",
            ))
        })
        .collect()
}

#[path = "tests/pointers_in_nomem_asm_block.rs"]
#[cfg(test)]
mod tests;
