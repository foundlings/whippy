use std::collections::HashSet;
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_syntax_rules::{
    empty_enum_variants_with_brackets, empty_enums, empty_structs_with_brackets,
    enum_variant_names, inconsistent_struct_constructor, module_name_repetitions, similar_names,
    unnecessary_wraps, upper_case_acronyms,
};

#[derive(Default)]
enum PreludeImports {
    #[default]
    Explicit,
    Uncertain,
}

#[derive(Default)]
pub struct Naming {
    constructors: Vec<ast::RecordExpr>,
    functions: Vec<ast::Fn>,
    variants: Vec<ast::Variant>,
    paths: HashSet<String>,
    shadowing_names: HashSet<String>,
    local_shadows: Vec<(ra_ap_syntax::TextRange, String)>,
    imports: PreludeImports,
}

impl Naming {
    pub fn observe(&mut self, node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
        let kind = node.kind();
        if let Some(item) = ast::Item::cast(node.clone()) {
            candidates.extend(module_name_repetitions::check(node));
            if matches!(
                item,
                ast::Item::Enum(_)
                    | ast::Item::Struct(_)
                    | ast::Item::Trait(_)
                    | ast::Item::TypeAlias(_)
            ) {
                upper_case_acronyms::check(node, candidates);
            }
        }
        if ast::Module::can_cast(kind) {
            candidates.extend(whippy_syntax_rules::inline_modules::check(node));
        }
        if ast::Struct::can_cast(kind) {
            candidates.extend(empty_structs_with_brackets::check(node));
        } else if ast::Enum::can_cast(kind) {
            enum_variant_names::check(node, candidates);
            candidates.extend(empty_enums::check(node));
        } else if let Some(function) = ast::Fn::cast(node.clone()) {
            similar_names::check(&function, candidates);
            if function.ret_type().is_some() {
                self.functions.push(function);
            }
        } else if let Some(expression) = ast::RecordExpr::cast(node.clone()) {
            self.constructors.push(expression);
        } else if let Some(variant) = ast::Variant::cast(node.clone()) {
            if variant.field_list().is_some() {
                self.variants.push(variant);
            }
        } else if let Some(expression) = ast::PathExpr::cast(node.clone())
            && !is_callee(&expression)
            && let Some(name) = expression.path().as_ref().and_then(last_name)
        {
            self.paths.insert(name);
        }
        if let Some(name) = ast::Name::cast(node.clone())
            && matches!(
                name.text(),
                "Option" | "Result" | "Some" | "Ok" | "std" | "core"
            )
        {
            // A nested function is visible within its enclosing body only.
            // Conservatively exclude that whole body, including nested items.
            if let Some(owner) = name
                .syntax()
                .parent()
                .and_then(ast::Fn::cast)
                .and_then(|item| {
                    item.syntax()
                        .ancestors()
                        .skip(1)
                        .filter_map(ast::Fn::cast)
                        .last()
                })
            {
                self.local_shadows
                    .push((owner.syntax().text_range(), name.text().to_string()));
            } else {
                self.shadowing_names.insert(name.text().to_string());
            }
        }
        if let Some(tree) = ast::UseTree::cast(node.clone()) {
            if tree.star_token().is_some() {
                self.imports = PreludeImports::Uncertain;
            } else if let Some(name) = tree.path().as_ref().and_then(last_name)
                && matches!(
                    name.as_str(),
                    "Option" | "Result" | "Some" | "Ok" | "std" | "core"
                )
            {
                self.shadowing_names.insert(name);
            }
        }
        if let Some(attr) = ast::Attr::cast(node.clone())
            && attr
                .simple_name()
                .is_some_and(|name| name == "no_implicit_prelude")
        {
            self.imports = PreludeImports::Uncertain;
        }
    }

    pub fn finish(self, candidates: &mut Vec<Candidate>) -> Vec<unnecessary_wraps::CheckedResult> {
        let mut results = Vec::new();
        for variant in self.variants {
            candidates.extend(empty_enum_variants_with_brackets::check(
                variant.syntax(),
                |name| self.paths.contains(name),
            ));
        }
        for function in self.functions {
            if let Some(finding) = unnecessary_wraps::check(&function, |name| {
                matches!(self.imports, PreludeImports::Uncertain)
                    || self.shadowing_names.contains(name)
                    || self.local_shadows.iter().any(|(range, spelling)| {
                        spelling == name && range.contains_range(function.syntax().text_range())
                    })
            }) {
                candidates.push(finding);
            } else {
                results.extend(unnecessary_wraps::CheckedResult::lower(&function));
            }
        }
        for expression in self.constructors {
            candidates.extend(inconsistent_struct_constructor::check(
                &expression,
                |path| local_struct(&expression, path),
            ));
        }
        results
    }
}

fn is_callee(expression: &ast::PathExpr) -> bool {
    expression
        .syntax()
        .parent()
        .and_then(ast::CallExpr::cast)
        .as_ref()
        .and_then(ast::CallExpr::expr)
        .is_some_and(|callee| callee.syntax() == expression.syntax())
}

fn last_name(path: &ast::Path) -> Option<String> {
    let name = path.segment()?.name_ref()?;
    Some(
        name.text()
            .strip_prefix("r#")
            .unwrap_or(name.text())
            .to_owned(),
    )
}

fn local_struct(expression: &ast::RecordExpr, path: &ast::Path) -> Option<ast::Struct> {
    if path.qualifier().is_some() {
        return None;
    }
    let name = last_name(path)?;
    let scopes = expression.syntax().ancestors();
    for scope in scopes {
        if !ast::StmtList::can_cast(scope.kind())
            && !ast::ItemList::can_cast(scope.kind())
            && !ast::SourceFile::can_cast(scope.kind())
        {
            continue;
        }
        let mut found = None;
        for item in scope.children().filter_map(ast::Item::cast) {
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "only items that can name the record constructor participate in local resolution"
            )]
            match item {
                ast::Item::Struct(item) if item.name().is_some_and(|id| id.text() == name) => {
                    if found.replace(item).is_some() {
                        return None;
                    }
                },
                ast::Item::TypeAlias(item) if item.name().is_some_and(|id| id.text() == name) => {
                    return None;
                },
                ast::Item::Enum(item) if item.name().is_some_and(|id| id.text() == name) => {
                    return None;
                },
                ast::Item::Union(item) if item.name().is_some_and(|id| id.text() == name) => {
                    return None;
                },
                ast::Item::Use(item) => {
                    let tree = item.use_tree()?;
                    let imported = tree
                        .rename()
                        .as_ref()
                        .and_then(ast::Rename::name)
                        .map(|id| id.text().to_string())
                        .or_else(|| tree.path().as_ref().and_then(last_name));
                    if imported.as_deref() == Some(name.as_str()) {
                        let path = tree.path()?;
                        let prefix = path.qualifier()?;
                        if prefix.syntax().text() != "super" {
                            return None;
                        }
                        return parent_struct(&scope, &last_name(&path)?);
                    }
                },
                _ => {},
            }
        }
        if found.is_some() || ast::ItemList::can_cast(scope.kind()) {
            return found;
        }
    }
    None
}

fn parent_struct(scope: &SyntaxNode, name: &str) -> Option<ast::Struct> {
    let parent = scope.parent()?.parent()?;
    let mut matching = parent
        .children()
        .filter_map(ast::Struct::cast)
        .filter(|item| item.name().is_some_and(|id| id.text() == name));
    let (Some(item), None) = (matching.next(), matching.next()) else {
        return None;
    };
    Some(item)
}
