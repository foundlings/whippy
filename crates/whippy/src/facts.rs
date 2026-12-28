use line_index::{LineIndex, WideEncoding};
use ra_ap_syntax::{ast, AstNode, TextRange, TextSize};
use whippy_modules::Extract;
use whippy_scopes::Scope;
use whippy_source::Parsed;
use crate::diagnostic::Position;

pub struct File {
    pub lossless_casts: Vec<whippy_resolved_rules::cast_lossless::Cast>,
    pub divisions: Vec<whippy_resolved_rules::integer_division::Division>,
    pub error_mappings: Vec<whippy_resolved_rules::map_err_ignore::Mapping>,
    pub division_assertions: Vec<whippy_resolved_rules::integer_division::Assertion>,
    pub equal_operands: Vec<whippy_resolved_rules::eq_op::Operation>,
    pub arithmetic: Vec<whippy_arithmetic_rules::Operation>,
    pub template_casts: bool,
    pub template_fields: bool,
    pub derives: Vec<TextRange>,
    pub test_scopes: Vec<TextRange>,
    pub invocations: Vec<whippy_invocation_rules::Invocation>,
    /// Derive and attribute macros, which are never expanded.
    pub opaque: Vec<(TextRange, String)>,
    pub references: Vec<whippy_resolved_rules::Reference>,
    /// `use a as b` pairs of this file.
    pub renames: Vec<(String, String)>,
    pub discards: Vec<whippy_resolved_rules::Discard>,
    pub clonings: Vec<whippy_resolved_rules::clone_on_copy::Cloning>,
    pub method_forwarding:
        Vec<whippy_resolved_rules::redundant_closure_for_method_calls::MethodForwarding>,
    pub forwarding: Vec<whippy_resolved_rules::redundant_closure::Forwarding>,
    pub borrows: Vec<whippy_resolved_rules::needless_borrow::Borrow>,
    pub numeric_fallbacks: Vec<whippy_resolved_rules::default_numeric_fallback::NumericFallback>,
    pub map_fallbacks: Vec<whippy_resolved_rules::map_unwrap_or::MapFallback>,
    pub identity_conversions: Vec<whippy_resolved_rules::useless_conversion::Conversion>,
    pub by_value: Vec<whippy_resolved_rules::ByValue>,
    pub object_lifetimes: Vec<whippy_syntax_rules::needless_lifetimes::Object>,
    pub updates: Vec<whippy_resolved_rules::needless_update::Update>,
    pub records: Vec<crate::record::Record>,
    pub unit_patterns: Vec<whippy_syntax_rules::unneeded_struct_pattern::BracedVariant>,
    pub reference_matches: Vec<whippy_syntax_rules::match_ref_pats::ReferenceMatch>,
    pub single_bindings: Vec<whippy_syntax_rules::match_single_binding::SingleBinding>,
    pub destructuring_matches:
        Vec<whippy_syntax_rules::infallible_destructuring_match::Destructuring>,
    pub boolean_matches: Vec<whippy_syntax_rules::match_bool::BooleanMatch>,
    pub overlaps: Vec<whippy_syntax_rules::match_overlapping_arm::Intervals>,
    pub matches: Vec<whippy_resolved_rules::Matching>,
    pub masks: Vec<whippy_resolved_rules::bit_mask::Comparison>,
    pub computing: Vec<whippy_resolved_rules::Computing>,
    pub indexing: Vec<whippy_resolved_rules::indexing_slicing::Access>,
    pub enumerations: Vec<whippy_resolved_rules::Enumeration>,
    pub declarations: Vec<crate::held_types::Declaration>,
    /// One-argument calls with the callee's last name.
    pub callings: Vec<(String, whippy_resolved_rules::Calling)>,
    /// What the observation mode asks about every method call.
    pub calls: Vec<whippy_evidence::Ask>,
    pub unreferenced: Vec<TextRange>,
    pub parameters: Vec<whippy_syntax_rules::unused_variables::Parameter>,
    pub imports: Vec<whippy_syntax_rules::unused_imports::Import>,
    pub signatures: Vec<whippy_syntax_rules::too_many_arguments::Signature>,
    pub candidates: Vec<whippy_candidate::Candidate>,
    pub requests: Vec<whippy_method_rules::Request>,
    pub scopes: Vec<(TextRange, Scope)>,
    lines: LineIndex,
}

impl Extract for File {
    fn extract(parsed: &Parsed<'_>) -> Self {
        let chains = parsed.key.edition.at_least_2024();
        let mut lossless_casts = Vec::new();
        let mut divisions = Vec::new();
        let mut error_mappings = Vec::new();
        let mut division_assertions = Vec::new();
        let mut equal_operands = Vec::new();
        let mut operations = Vec::new();
        let mut calls = Vec::new();
        let mut template_casts = false;
        let mut template_fields = false;
        let mut invocations = Vec::new();
        let mut opaque = Vec::new();
        let mut references = Vec::new();
        let mut renames = Vec::new();
        let mut discards = Vec::new();
        let mut clonings = Vec::new();
        let mut method_forwarding = Vec::new();
        let mut forwarding = Vec::new();
        let mut borrows = Vec::new();
        let mut numeric_fallbacks = Vec::new();
        let mut map_fallbacks = Vec::new();
        let mut identity_conversions = Vec::new();
        let mut by_value = Vec::new();
        let mut object_lifetimes = Vec::new();
        let mut updates = Vec::new();
        let mut records = Vec::new();
        let mut matches = Vec::new();
        let mut unit_patterns = Vec::new();
        let mut reference_matches = Vec::new();
        let mut single_bindings = Vec::new();
        let mut destructuring_matches = Vec::new();
        let mut boolean_matches = Vec::new();
        let mut overlaps = Vec::new();
        let mut masks = Vec::new();
        let mut computing = Vec::new();
        let mut indexing = Vec::new();
        let mut enumerations = Vec::new();
        let mut declarations = Vec::new();
        let mut callings = Vec::new();
        let mut imports = whippy_syntax_rules::unused_imports::Imports::default();
        let mut requests = Vec::new();
        let mut parameters = Vec::new();
        let mut functions = whippy_syntax_rules::dead_code::Functions::default();
        let mut signatures = Vec::new();
        let mut candidates = Vec::new();
        let mut derives = Vec::new();
        let mut test_scopes: Vec<TextRange> = Vec::new();
        let mut scopes = Vec::new();
        let mut last = None;
        for attr in
            parsed
                .file
                .syntax()
                .descendants()
                .inspect(|node| {
                    if ast::MethodCallExpr::can_cast(node.kind())
                        || ast::CallExpr::can_cast(node.kind())
                    {
                        calls.extend(whippy_call_site::CallSite::lower(node).map(|_call| {
                            let range = node.text_range();
                            whippy_evidence::Ask {
                                span: whippy_evidence::Span {
                                    start: range.start().into(),
                                    end: range.end().into(),
                                },
                                want: whippy_evidence::Want::Definition,
                            }
                        }));
                        requests.extend(whippy_method_rules::Request::lower(node));
                    }
                })
                .inspect(|node| {
                    use whippy_syntax_rules::{
                        unsafe_code, as_conversions, too_many_arguments::Signature,
                    };
                    lossless_casts.extend(whippy_resolved_rules::cast_lossless::Cast::lower(node));
                    divisions.extend(whippy_resolved_rules::integer_division::Division::lower(
                        node,
                    ));
                    error_mappings.extend(whippy_resolved_rules::map_err_ignore::Mapping::lower(node));
 division_assertions.extend(
                        whippy_resolved_rules::integer_division::Assertion::lower(node),
                    );
                    equal_operands.extend(whippy_resolved_rules::eq_op::Operation::lower(node));
                    operations
                        .extend(whippy_arithmetic_rules::Operation::lower(node).or_else(|| {
                            whippy_arithmetic_rules::Operation::overloaded_shift(node)
                        }));
                    if !template_fields && ast::MacroRules::can_cast(node.kind()) {
                        template_fields = whippy_syntax_rules::redundant_field_names::may_expand(node);
                    }
                    if !template_casts && ast::MacroRules::can_cast(node.kind()) {
                        template_casts = node.descendants_with_tokens().any(|token| {
                            token.as_token().is_some_and(|token| token.text() == "as")
                        });
                    }
                    invocations.extend(whippy_invocation_rules::Invocation::lower(node));
                    opaque.extend(whippy_invocation_rules::opaque::macros(node));
                    references.extend(whippy_resolved_rules::Reference::lower(node));
                    renames.extend(whippy_resolved_rules::rename(node));
                    discards.extend(whippy_resolved_rules::Discard::lower(node));
                    clonings.extend(whippy_resolved_rules::clone_on_copy::Cloning::lower(node));
                    method_forwarding.extend(whippy_resolved_rules::redundant_closure_for_method_calls::MethodForwarding::lower(node));
                    forwarding.extend(whippy_resolved_rules::redundant_closure::Forwarding::lower(
                        node,
                    ));
                    borrows.extend(
                        whippy_resolved_rules::needless_borrow::Borrow::lower(node),
                    );
                    numeric_fallbacks.extend(
                        whippy_resolved_rules::default_numeric_fallback::NumericFallback::lower(
                            node,
                        ),
                    );
                    map_fallbacks.extend(whippy_resolved_rules::map_unwrap_or::MapFallback::lower(
                        node,
                    ));
                    identity_conversions
                        .extend(whippy_resolved_rules::useless_conversion::Conversion::lower(node));
                    by_value.extend(whippy_resolved_rules::ByValue::lower(node));
                    updates.extend(whippy_resolved_rules::needless_update::Update::lower(node));
                    records.extend(crate::record::Record::lower(node));
                    matches.extend(whippy_resolved_rules::Matching::lower(node));
                    masks.extend(whippy_resolved_rules::bit_mask::Comparison::lower(node));
                    computing.extend(whippy_resolved_rules::Computing::lower(node));
                    indexing.extend(whippy_resolved_rules::indexing_slicing::Access::lower(node));
                    enumerations.extend(whippy_resolved_rules::Enumeration::lower(node));
                    declarations.extend(crate::held_types::Declaration::lower(node));
                    callings.extend(whippy_resolved_rules::Calling::lower(node));
                    imports.observe(node);
                    functions.observe(node);
                    candidates.extend(unsafe_code::check(node));
                    candidates.extend(whippy_syntax_rules::while_true::check(node));
                    whippy_syntax_rules::redundant_semicolons::check(node, &mut candidates);
                    candidates.extend(as_conversions::check(node));
                    if let Some(elision) = whippy_syntax_rules::needless_lifetimes::check(node) {
                        use whippy_syntax_rules::needless_lifetimes::Elision;
                        match elision {
                            Elision::Direct(candidate) => candidates.push(candidate),
                            Elision::Object(site) => object_lifetimes.push(site),
                        }
                    }
                    whippy_syntax_rules::unreachable_patterns::check(node, &mut candidates);
                    candidates.extend(whippy_syntax_rules::redundant_at_rest_pattern::check(node));
                    whippy_syntax_rules::unneeded_field_pattern::check(node, &mut candidates);
                    unit_patterns.extend(whippy_syntax_rules::unneeded_struct_pattern::BracedVariant::lower(node));
                    if let Some(site) = whippy_syntax_rules::match_ref_pats::ReferenceMatch::lower(node) {
                        if site.question().is_none() {
                            candidates.extend(site.check(&whippy_evidence::Facts::default()));
                        } else {
                            reference_matches.push(site);
                        }
                    }
                    if let Some(site) = whippy_syntax_rules::match_single_binding::SingleBinding::lower(node) {
                        if site.question().is_none() {
                            candidates.extend(site.check(&whippy_evidence::Facts::default()));
                        } else {
                            single_bindings.push(site);
                        }
                    }
                    destructuring_matches.extend(whippy_syntax_rules::infallible_destructuring_match::Destructuring::lower(node));
                    if let Some(site) = whippy_syntax_rules::match_bool::BooleanMatch::lower(node) {
                        if site.question().is_none() {
                            candidates.extend(site.check(&whippy_evidence::Facts::default()));
                        } else {
                            boolean_matches.push(site);
                        }
                    }
                    if let Some(intervals) = whippy_syntax_rules::match_overlapping_arm::Intervals::lower(node) {
                        if intervals.asks().next().is_none() {
                            candidates.extend(intervals.check(&whippy_evidence::Facts::default()));
                        } else {
                            overlaps.push(intervals);
                        }
                    }
                    candidates.extend(whippy_syntax_rules::collapsible_if::check(node, chains));
                    candidates.extend(whippy_syntax_rules::redundant_field_names::check(node));
                    signatures.extend(Signature::lower(node));
                    whippy_syntax_rules::unused_variables::Parameter::collect(node, parsed.text, &mut parameters);
                })
                .filter_map(ast::Attr::cast)
        {
            let Some(owner) = attr.syntax().parent() else {
                continue;
            };
            if attr.simple_name().as_deref() == Some("derive") {
                derives.push(attr.syntax().text_range());
            }
            let range = owner.text_range();
            // Source order lets us retain only disjoint outer test scopes.
            if test_scopes.last().is_none_or(|outer| !outer.contains_range(range))
                && whippy_invocation_rules::panic::test_scope(&attr) {
                test_scopes.push(range);
            }
            if last == Some(range) {
                continue;
            }
            last = Some(range);
            scopes.push((
                range,
                Scope::lower(owner.children().filter_map(ast::Attr::cast)),
            ));
        }
        let words = whippy_syntax_rules::spellings::Spellings::new(parsed.text);
        Self {
            unreferenced: functions.finish(&words),
            lossless_casts,
            divisions,
            error_mappings,
            division_assertions,
            equal_operands,
            arithmetic: operations,
            calls,
            template_casts,
            template_fields,
            derives,
            test_scopes,
            invocations,
            opaque,
            references,
            renames,
            discards,
            clonings,
            method_forwarding,
            forwarding,
            borrows,
            numeric_fallbacks,
            map_fallbacks,
            identity_conversions,
            by_value,
            object_lifetimes,
            updates,
            records,
            matches,
            unit_patterns,
            reference_matches,
            single_bindings,
            destructuring_matches,
            boolean_matches,
            overlaps,
            masks,
            computing,
            indexing,
            enumerations,
            declarations,
            callings,
            imports: imports.finish(&words),
            signatures,
            parameters,
            candidates,
            requests,
            scopes,
            lines: LineIndex::new(parsed.text),
        }
    }
}
impl File {
    pub fn position(&self, offset: TextSize) -> Option<Position> {
        let pos = self
            .lines
            .to_wide(WideEncoding::Utf32, self.lines.try_line_col(offset)?)?;
        Some(Position {
            line: usize::from(TextSize::from(pos.line)).saturating_add(1),
            column: usize::from(TextSize::from(pos.col)).saturating_add(1),
        })
    }
}
