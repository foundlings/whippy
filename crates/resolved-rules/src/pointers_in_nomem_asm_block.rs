use ra_ap_syntax::{AstNode, NodeOrToken, SyntaxNode, TextRange, ast};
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
    if let Some(asm) = ast::AsmExpr::cast(node.clone()) {
        return lower_asm(&asm);
    }
    let Some(call) = ast::MacroCall::cast(node.clone()) else {
        return Vec::new();
    };
    lower_asm_macro(&call)
}

fn lower_asm(asm: &ast::AsmExpr) -> Vec<Site> {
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
            Some(Site::from_group_ranges(
                expression.syntax().text_range(),
                crate::code_range(&report),
                asm.syntax().text_range(),
                PointerCheck::AnyPointerOperand,
                &LINT,
                "passing a pointer to a nomem asm block",
            ))
        })
        .collect()
}

fn lower_asm_macro(call: &ast::MacroCall) -> Vec<Site> {
    if !call
        .path()
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
        .is_some_and(|name| name.text() == "asm")
    {
        return Vec::new();
    }
    let Some(tree) = call.token_tree() else {
        return Vec::new();
    };
    let elements = inner_elements(tree.syntax());
    let operands = split_operands(&elements);
    let has_nomem = operands.iter().any(|operand| {
        starts_with(operand, "options")
            && operand
                .iter()
                .any(|element| contains_token_text(element, "nomem"))
    });
    if !has_nomem {
        return Vec::new();
    }
    operands
        .iter()
        .filter_map(|elements| input_expression_range(elements))
        .map(|(question, report)| {
            Site::from_group_ranges(
                question,
                report,
                call.syntax().text_range(),
                PointerCheck::AsmMacroInput,
                &LINT,
                "passing a pointer to a nomem asm block",
            )
        })
        .collect()
}

type Element = NodeOrToken<SyntaxNode, ra_ap_syntax::SyntaxToken>;

fn inner_elements(tree: &SyntaxNode) -> Vec<Element> {
    let mut elements = tree
        .children_with_tokens()
        .filter(|element| {
            !element
                .as_token()
                .is_some_and(|token| token.kind().is_trivia())
        })
        .collect::<Vec<_>>();
    let paired = elements
        .first()
        .and_then(element_text)
        .zip(elements.last().and_then(element_text));
    if paired.is_some_and(|(opening, closing)| {
        matches!((opening, closing), ("(", ")") | ("[", "]") | ("{", "}"))
    }) {
        elements.remove(0);
        elements.pop();
    }
    elements
}

fn split_operands(elements: &[Element]) -> Vec<Vec<Element>> {
    let mut operands = Vec::new();
    let mut current = Vec::new();
    for element in elements {
        if element_text(element) == Some(",") {
            if !current.is_empty() {
                operands.push(std::mem::take(&mut current));
            }
        } else {
            current.push(element.clone());
        }
    }
    if !current.is_empty() {
        operands.push(current);
    }
    operands
}

fn element_text(element: &Element) -> Option<&str> {
    element.as_token().map(|token| token.text().as_ref())
}

fn starts_with(elements: &[Element], expected: &str) -> bool {
    elements.first().and_then(element_text) == Some(expected)
}

fn contains_token_text(element: &Element, expected: &str) -> bool {
    if element_text(element) == Some(expected) {
        return true;
    }
    element.as_node().is_some_and(|node| {
        node.descendants_with_tokens().any(|element| {
            element
                .into_token()
                .is_some_and(|token| token.text() == expected)
        })
    })
}

fn input_expression_range(elements: &[Element]) -> Option<(TextRange, TextRange)> {
    if starts_with(elements, "options") {
        return None;
    }
    let direction = elements
        .iter()
        .position(|element| element_text(element) == Some("="))
        .map_or(0, |equals| equals.saturating_add(1));
    let mode = elements.get(direction).and_then(element_text)?;
    if !matches!(mode, "in" | "inout" | "inlateout") {
        return None;
    }
    if elements
        .get(direction.saturating_add(1))?
        .as_node()
        .is_none()
    {
        return None;
    }
    let expression_start = direction.saturating_add(2);
    let arrow = elements
        .iter()
        .enumerate()
        .skip(expression_start)
        .find(|(_, element)| element_text(element) == Some("=>"))
        .map_or(elements.len(), |(index, _)| index);
    let first = elements.get(expression_start)?;
    let last = elements.get(arrow.saturating_sub(1))?;
    let question = TextRange::new(first.text_range().start(), last.text_range().end());
    let report = TextRange::new(
        elements.first()?.text_range().start(),
        elements.last()?.text_range().end(),
    );
    Some((question, report))
}

#[path = "tests/pointers_in_nomem_asm_block.rs"]
#[cfg(test)]
mod tests;
