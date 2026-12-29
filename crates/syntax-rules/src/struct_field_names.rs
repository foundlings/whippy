//! Repeated names and shared affixes on written struct fields.
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::struct_field_names",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub enum CommonAffix {
    Prefix(String),
    Suffix(String),
}

impl CommonAffix {
    const fn kind(&self) -> &'static str {
        match self {
            Self::Prefix(_) => "prefix",
            Self::Suffix(_) => "postfix",
        }
    }

    #[must_use]
    pub fn message(&self) -> String {
        let word = match self {
            Self::Prefix(word) | Self::Suffix(word) => word,
        };
        format!("all fields have the same {}: `{word}`", self.kind())
    }
}

#[must_use]
pub fn check(
    structure: &ast::Struct,
    candidates: &mut Vec<Candidate>,
) -> Option<(TextRange, CommonAffix)> {
    if structure.visibility().is_some() || crate::has_cfg_attribute(structure.syntax()) {
        return None;
    }
    let ast::FieldList::RecordFieldList(fields) = structure.field_list()? else {
        return None;
    };
    let fields = fields.fields().collect::<Vec<_>>();
    if fields.len() < 3
        || fields
            .iter()
            .any(|field| crate::has_cfg_attribute(field.syntax()))
    {
        return None;
    }
    let structure_name = structure.name()?.ident_token()?;
    let snake = snake_case(crate::identifier(&structure_name));
    let name_words = snake.split('_').collect::<Vec<_>>();
    let names = fields
        .iter()
        .map(|field| field.name()?.ident_token())
        .collect::<Option<Vec<_>>>()?;
    for (field, name) in fields.iter().zip(&names) {
        let Some(range) = crate::item_span(field.syntax()) else {
            continue;
        };
        let words = crate::identifier(name).split('_').collect::<Vec<_>>();
        if words.starts_with(&name_words) {
            candidates.push(Candidate {
                lint: &LINT,
                range,
                message: "field name starts with the struct's name",
            });
        }
        if words.len() > name_words.len() && words.ends_with(&name_words) {
            candidates.push(Candidate {
                lint: &LINT,
                range,
                message: "field name ends with the struct's name",
            });
        }
    }
    if !fields
        .iter()
        .any(|field| field.ty().as_ref().is_some_and(written_non_boolean))
    {
        return None;
    }
    let affix = common_affix(&names)?;
    let range = crate::item_span(structure.syntax())?;
    candidates.push(Candidate {
        lint: &LINT,
        range,
        message: affix.kind(),
    });
    Some((range, affix))
}

fn snake_case(name: &str) -> String {
    let mut snake = String::new();
    for (index, character) in name.chars().enumerate() {
        if character.is_uppercase() {
            if index != 0 {
                snake.push('_');
            }
            snake.extend(character.to_lowercase());
        } else {
            snake.push(character);
        }
    }
    snake
}

fn common_affix(names: &[ra_ap_syntax::SyntaxToken]) -> Option<CommonAffix> {
    let mut names = names
        .iter()
        .map(|name| crate::identifier(name).split('_').collect::<Vec<_>>());
    let first = names.next()?;
    if first.len() < 2 {
        return None;
    }
    let mut prefix = first.len();
    let mut suffix = first.len();
    for words in names {
        if words.len() < 2 {
            return None;
        }
        prefix = first
            .iter()
            .zip(&words)
            .take(prefix)
            .take_while(|(a, b)| a == b)
            .count();
        suffix = first
            .iter()
            .rev()
            .zip(words.iter().rev())
            .take(suffix)
            .take_while(|(a, b)| a == b)
            .count();
    }
    let front = first.get(..prefix)?.join("_");
    if front.chars().any(|character| character != '_') {
        return Some(CommonAffix::Prefix(front));
    }
    let back = first.get(first.len().checked_sub(suffix)?..)?;
    let mut back_name = back.join("_");
    if back.last().is_some_and(|word| word.is_empty()) {
        back_name.push('_');
    }
    (!back_name.is_empty()).then_some(CommonAffix::Suffix(back_name))
}

fn written_non_boolean(ty: &ast::Type) -> bool {
    match ty {
        ast::Type::PathType(ty) => ty
            .path()
            .and_then(|path| path.as_single_name_ref())
            .is_some_and(|name| {
                matches!(
                    name.text(),
                    "char"
                        | "str"
                        | "u8"
                        | "u16"
                        | "u32"
                        | "u64"
                        | "u128"
                        | "usize"
                        | "i8"
                        | "i16"
                        | "i32"
                        | "i64"
                        | "i128"
                        | "isize"
                        | "f16"
                        | "f32"
                        | "f64"
                        | "f128"
                )
            }),
        ast::Type::RefType(_)
        | ast::Type::PtrType(_)
        | ast::Type::TupleType(_)
        | ast::Type::ArrayType(_)
        | ast::Type::SliceType(_)
        | ast::Type::FnPtrType(_) => true,
        ast::Type::DynTraitType(_)
        | ast::Type::ForType(_)
        | ast::Type::ImplTraitType(_)
        | ast::Type::InferType(_)
        | ast::Type::MacroType(_)
        | ast::Type::NeverType(_)
        | ast::Type::ParenType(_)
        | ast::Type::PatternType(_) => false,
    }
}
