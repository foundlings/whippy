use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn accepts_only_elided_str_returns_with_literal_exit_values() {
    let source = SourceFile::parse(
        "struct Holder<'a>(&'a str);\
         impl<'a> Holder<'a> {\
             fn direct(&self) -> &str { \"fixed\" }\
             fn explicit(&self, flag: bool) -> &str { if flag { return \"one\"; } \"two\" }\
             fn field(&self) -> &str { self.0 }\
             fn mixed(&self, flag: bool) -> &str { if flag { return self.0; } \"fixed\" }\
             fn static_value(&self) -> &'static str { \"fixed\" }\
             fn conditional(&self, flag: bool) -> &str { if flag { \"one\" } else { \"two\" } }\
             fn nested(&self) -> &str { fn inner<'b>(value: &'b str) -> &str { return value; } let _ = inner; let closure = || -> &str { self.0 }; let _ = closure; \"fixed\" }\
         }\
         trait Label { fn label(&self) -> &str; }\
         impl Label for u8 { fn label(&self) -> &str { \"label\" } }",
        Edition::Edition2024,
    )
    .tree();
    let found = source
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(super::lower)
        .map(|candidate| {
            source
                .syntax()
                .text()
                .slice(candidate.range)
                .to_string()
        })
        .collect::<Vec<_>>();
    assert_eq!(found, ["&str", "&str", "&str", "&str"]);
}

#[test]
fn no_literal_bound_is_reported_without_a_literal_tail() {
    let source = SourceFile::parse(
        "fn field<'a>(value: &'a str) -> &str { value }\
         fn conditional(flag: bool) -> &str { if flag { \"one\" } else { \"two\" } }\
         fn explicit_only(flag: bool) -> &str { if flag { return \"one\"; } return \"two\"; }",
        Edition::Edition2024,
    )
    .tree();
    let found = source
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .filter_map(super::lower)
        .count();
    assert_eq!(found, 0);
}
