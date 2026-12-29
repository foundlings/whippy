//! Calls whose written receiver is a directly typed box of a trait object.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextSize,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::type_id_on_box",
    groups: &["clippy::default", "clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

enum BindingType {
    BoxedTraitObject,
    Other,
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "type_id" {
        return None;
    }
    let receiver = call.receiver()?;
    let name = receiver.syntax().text().to_string();
    if name.is_empty()
        || name
            .chars()
            .any(|character| !character.is_alphanumeric() && character != '_')
    {
        return None;
    }
    let function = node.ancestors().find_map(ast::Fn::cast)?;
    let call_start = node.text_range().start();
    let mut nearest: Option<(TextSize, BindingType)> = None;

    for parameter in function.param_list()?.params() {
        if parameter.pat().and_then(binding_name).as_deref() == Some(name.as_str()) {
            let binding_type = parameter
                .ty()
                .map_or(BindingType::Other, |ty| receiver_type(&ty));
            retain_nearest(
                &mut nearest,
                function.syntax().text_range().start(),
                binding_type,
            );
        }
    }
    for closure in node.ancestors().filter_map(ast::ClosureExpr::cast) {
        if let Some(parameters) = closure.param_list() {
            for parameter in parameters.params() {
                if parameter.pat().and_then(binding_name).as_deref() == Some(name.as_str()) {
                    let binding_type = parameter
                        .ty()
                        .map_or(BindingType::Other, |ty| receiver_type(&ty));
                    retain_nearest(
                        &mut nearest,
                        closure.syntax().text_range().start(),
                        binding_type,
                    );
                }
            }
        }
    }
    for statement in function
        .syntax()
        .descendants()
        .filter_map(ast::LetStmt::cast)
    {
        if statement.syntax().text_range().start() >= call_start
            || !binding_block_contains_call(node, &statement)
            || statement.pat().and_then(binding_name).as_deref() != Some(name.as_str())
        {
            continue;
        }
        let binding_type = statement
            .ty()
            .map_or(BindingType::Other, |ty| receiver_type(&ty));
        retain_nearest(
            &mut nearest,
            statement.syntax().text_range().start(),
            binding_type,
        );
    }

    matches!(nearest, Some((_, BindingType::BoxedTraitObject))).then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "calling `.type_id()` on a boxed trait object reports the box type",
    })
}

fn binding_name(pattern: ast::Pat) -> Option<String> {
    let ast::Pat::IdentPat(binding) = pattern else {
        return None;
    };
    Some(binding.name()?.text().to_string())
}

fn receiver_type(ty: &ast::Type) -> BindingType {
    let written = ty
        .syntax()
        .text()
        .to_string()
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect::<String>();
    let explicit_box = [
        "std::boxed::Box<",
        "&std::boxed::Box<",
        "alloc::boxed::Box<",
        "&alloc::boxed::Box<",
    ]
    .iter()
    .any(|prefix| written.starts_with(prefix));
    let bare_box = (written.starts_with("Box<") || written.starts_with("&Box<"))
        && !box_name_is_shadowed(ty.syntax());
    let has_dynamic_trait = ty
        .syntax()
        .descendants()
        .any(|node| ast::DynTraitType::can_cast(node.kind()));
    if (explicit_box || bare_box) && has_dynamic_trait {
        BindingType::BoxedTraitObject
    } else {
        BindingType::Other
    }
}

fn box_name_is_shadowed(ty: &SyntaxNode) -> bool {
    let Some(root) = ty.ancestors().last() else {
        return true;
    };
    let declared = root.descendants().any(|node| {
        let name = if let Some(item) = ast::Struct::cast(node.clone()) {
            item.name()
        } else if let Some(item) = ast::Enum::cast(node.clone()) {
            item.name()
        } else if let Some(item) = ast::Union::cast(node.clone()) {
            item.name()
        } else if let Some(item) = ast::TypeAlias::cast(node.clone()) {
            item.name()
        } else if let Some(item) = ast::Trait::cast(node) {
            item.name()
        } else {
            None
        };
        name.is_some_and(|name| name.text() == "Box")
    });
    let imported = root.descendants().filter_map(ast::Use::cast).any(|item| {
        let written = item
            .syntax()
            .text()
            .to_string()
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>();
        written.contains("Box")
            && !(written.contains("std::boxed::Box")
                || written.contains("alloc::boxed::Box")
                || written.contains("std::boxed::{Box")
                || written.contains("alloc::boxed::{Box"))
    });
    declared || imported
}

fn binding_block_contains_call(call: &SyntaxNode, statement: &ast::LetStmt) -> bool {
    statement
        .syntax()
        .ancestors()
        .filter_map(ast::BlockExpr::cast)
        .any(|binding_block| {
            call.ancestors()
                .filter_map(ast::BlockExpr::cast)
                .any(|call_block| {
                    call_block.syntax().text_range() == binding_block.syntax().text_range()
                })
        })
}

fn retain_nearest(
    nearest: &mut Option<(TextSize, BindingType)>,
    start: TextSize,
    binding_type: BindingType,
) {
    if nearest
        .as_ref()
        .is_none_or(|(current, _)| start >= *current)
    {
        *nearest = Some((start, binding_type));
    }
}

#[cfg(test)]
#[path = "tests/type_id_on_box.rs"]
mod tests;
