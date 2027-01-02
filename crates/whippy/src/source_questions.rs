//! Typed worker demand for each active source occurrence.
use crate::{
    changes::Selection,
    methods::{Demand, Mode},
    source_policy::{Active, Checked},
};
use whippy_evidence::Ask;

impl<'a> Active<'a> {
    pub(crate) fn demand(&self, selection: &Selection<'_>, mode: Mode) -> Option<Demand<'a>> {
        if self.source.activation != whippy_modules::Activation::Active {
            return None;
        }
        let mut asks = self.asks(mode);
        let every = matches!(mode, Mode::Observe);
        if matches!(self.checked, Checked::Whole) {
            let file = &self.source.facts;
            asks.extend(file.dormant_tuple_items.asks().filter(|ask| {
                every
                    || self.enabled(
                        ra_ap_syntax::TextRange::new(ask.span.start.into(), ask.span.end.into()),
                        &whippy_syntax_rules::dormant_tuple_items::LINT,
                    )
            }));
            asks.extend(
                file.c_void_returns
                    .iter()
                    .filter(|site| {
                        every
                            || self
                                .enabled(site.range, &whippy_resolved_rules::c_void_returns::LINT)
                    })
                    .map(|site| site.question()),
            );
            asks.extend(
                file.legacy_numeric
                    .iter()
                    .filter(|s| {
                        every
                            || self.enabled(
                                s.range,
                                &whippy_syntax_rules::legacy_numeric_constants::LINT,
                            )
                    })
                    .map(|s| s.ask),
            );
            asks.extend(
                file.macro_paren_sites
                    .iter()
                    .filter(|site| {
                        every
                            || self.enabled(site.range(), &whippy_syntax_rules::double_parens::LINT)
                    })
                    .map(whippy_syntax_rules::double_parens::MacroSite::ask),
            );
            asks.extend(
                file.expect_messages
                    .iter()
                    .filter(|s| {
                        every
                            || self.enabled(s.range, &whippy_resolved_rules::expect_fun_call::LINT)
                    })
                    .flat_map(whippy_resolved_rules::expect_fun_call::Site::questions),
            );
            asks.extend(file.unit_calls.asks(self, every));
            if !self.package.settings.disallowed_fields.is_empty() {
                asks.extend(
                    file.field_sites
                        .iter()
                        .flat_map(whippy_resolved_rules::disallowed_fields::Site::questions),
                );
            }
            if !self.package.settings.await_holding_invalid_types.is_empty() {
                asks.extend(
                    file.await_sites.iter().flat_map(
                        whippy_resolved_rules::await_holding_invalid_type::Site::questions,
                    ),
                );
            }
            if !self.package.settings.enforced_import_renames.is_empty() {
                asks.extend(
                    file.references
                        .iter()
                        .filter(|reference| {
                            reference.kind == whippy_resolved_rules::Kind::Import
                                && self.enabled(
                                    reference.range,
                                    &whippy_resolved_rules::missing_enforced_import_renames::LINT,
                                )
                        })
                        .map(whippy_resolved_rules::Reference::ask),
                );
            }
            file.doc_contracts.asks(self, every, &mut asks);
            asks.extend(
                file.result_wrappers
                    .iter()
                    .filter(|site| {
                        every
                            || self
                                .enabled(site.range, &whippy_syntax_rules::unnecessary_wraps::LINT)
                    })
                    .flat_map(whippy_syntax_rules::unnecessary_wraps::CheckedResult::questions),
            );
            asks.extend(
                file.method_sites
                    .by_value
                    .iter()
                    .filter(|site| {
                        every
                            || self.enabled(
                                site.range,
                                &whippy_syntax_rules::wrong_self_convention::LINT,
                            )
                    })
                    .map(whippy_syntax_rules::wrong_self_convention::ByValue::question),
            );
            asks.extend(
                file.method_sites
                    .constructors
                    .iter()
                    .filter(|site| {
                        every
                            || self.enabled(
                                site.range,
                                &whippy_syntax_rules::new_without_default::LINT,
                            )
                    })
                    .map(whippy_syntax_rules::new_without_default::Constructor::question),
            );
            asks.extend(
                file.map_or_predicates
                    .iter()
                    .filter(|site| {
                        every
                            || self.enabled(
                                site.range,
                                &whippy_resolved_rules::unnecessary_map_or::LINT,
                            )
                    })
                    .map(whippy_resolved_rules::unnecessary_map_or::Site::question),
            );
            asks.extend(
                file.ascii_comparisons
                    .iter()
                    .filter(|site| {
                        every
                            || self.enabled(
                                site.range,
                                &whippy_resolved_rules::manual_ignore_case_cmp::LINT,
                            )
                    })
                    .flat_map(whippy_resolved_rules::manual_ignore_case_cmp::Site::questions),
            );
            asks.extend(
                file.ascii_ranges
                    .iter()
                    .filter(|site| {
                        every
                            || self.enabled(
                                site.range,
                                &whippy_resolved_rules::manual_is_ascii_check::LINT,
                            )
                    })
                    .map(whippy_resolved_rules::manual_is_ascii_check::Site::question),
            );
            asks.extend(
                file.string_sites
                    .iter()
                    .filter(|site| every || self.enabled(site.range, site.lint))
                    .flat_map(whippy_resolved_rules::string_sites::Site::questions),
            );
            asks.extend(
                file.string_additions
                    .iter()
                    .filter(|site| {
                        every
                            || self.enabled(site.range(), &whippy_resolved_rules::string_add::LINT)
                    })
                    .flat_map(whippy_resolved_rules::string_add::Site::questions),
            );
            asks.extend(
                file.string_add_assignments
                    .iter()
                    .filter(|site| {
                        every
                            || self.enabled(
                                site.range,
                                &whippy_resolved_rules::string_add_assign::LINT,
                            )
                    })
                    .flat_map(whippy_resolved_rules::string_sites::Site::questions),
            );
        }
        asks.extend(self.plans.requests());
        if asks.is_empty() {
            return None;
        }
        Some(Demand {
            file: self.source.physical.as_ref(),
            key: self.source.key,
            unit: self.unit().clone(),
            targets: self.targets(every),
            member: match selection {
                Selection::Full => None,
                Selection::Local(_) | Selection::Files(_) => {
                    Some(self.visit.target.package.name.as_str())
                },
            },
            asks,
        })
    }

    fn references<'s>(
        &'s self,
        settings: &'s whippy_clippy_config::settings::Settings,
    ) -> impl Iterator<Item = Ask> + 's {
        let file = &self.source.facts;
        let spellings = whippy_resolved_rules::Spellings::new(
            settings
                .disallowed_methods
                .iter()
                .chain(&settings.disallowed_types),
            &file.renames,
        );
        let listed = file
            .references
            .iter()
            .filter(move |reference| {
                spellings.could_name(reference)
                    && (self.enabled(
                        reference.range,
                        &whippy_resolved_rules::disallowed_methods::LINT,
                    ) || self.enabled(
                        reference.range,
                        &whippy_resolved_rules::disallowed_types::LINT,
                    ))
            })
            .map(whippy_resolved_rules::Reference::ask);
        let msrv = file
            .references
            .iter()
            .filter(|reference| {
                reference.kind == whippy_resolved_rules::Kind::Method
                    && reference.name == "is_none_or"
                    && (reference.has_local_msrv() || settings.msrv.is_some())
                    && self.enabled(
                        reference.range,
                        &whippy_resolved_rules::incompatible_msrv::LINT,
                    )
            })
            .map(whippy_resolved_rules::Reference::definition_ask);
        listed.chain(msrv)
    }

    /// What the rules enabled here need to know. Observation asks everything.
    fn asks(&self, mode: crate::methods::Mode) -> Vec<Ask> {
        match &self.checked {
            Checked::Whole => {},
            Checked::Affected(held) => {
                let mut questions = self
                    .sizes(held)
                    .map(whippy_resolved_rules::large_enum_variant::question)
                    .collect::<Vec<_>>();
                questions.extend(
                    self.source
                        .facts
                        .records
                        .iter()
                        .filter(|record| {
                            held.contains(&record.range) && self.includes(record.range)
                        })
                        .map(crate::record::Record::ask),
                );
                if let Some(settings) = &self.package.added {
                    questions.extend(self.references(settings));
                    if !settings.disallowed_macros.is_empty() {
                        questions.extend(
                            self.source
                                .facts
                                .invocations
                                .iter()
                                .filter(|inv| self.disallowed_macro_enabled(inv))
                                .map(|inv| inv.ask(true)),
                        );
                    }
                }
                return questions;
            },
            Checked::Nothing => return Vec::new(),
        }
        let file = &self.source.facts;
        let every = matches!(mode, crate::methods::Mode::Observe);
        let calls = file
            .requests
            .iter()
            .filter(|request| {
                let (range, lint) = request.target();
                every || self.enabled(range, lint)
            })
            .flat_map(whippy_method_rules::Request::asks);
        let imports = file
            .imports
            .iter()
            .filter(|import| {
                every
                    || import
                        .target()
                        .is_some_and(|(range, lint)| self.enabled(range, lint))
            })
            .flat_map(whippy_syntax_rules::unused_imports::Import::asks);
        let wildcard_imports = file
            .wildcard_imports
            .asks()
            .filter(|(range, _)| {
                every || self.enabled(*range, &whippy_syntax_rules::wildcard_imports::LINT)
            })
            .map(|(_, ask)| ask);
        let casts = file.lossless_casts.iter().flat_map(|cast| {
            use whippy_resolved_rules::{cast_lossless, cast_possible_truncation};
            let truncation = cast.is_runtime()
                && (every || self.enabled(cast.range, &cast_possible_truncation::LINT));
            let widths = !cast.has_macro_tokens()
                && (every
                    || self.enabled(cast.range, &whippy_resolved_rules::cast_possible_wrap::LINT)
                    || self.enabled(
                        cast.range,
                        &whippy_resolved_rules::cast_precision_loss::LINT,
                    ));
            let unnecessary =
                every || self.enabled(cast.range, &whippy_resolved_rules::unnecessary_cast::LINT);
            let same_type = unnecessary && !cast.has_macro_tokens() && cast.may_be_same_primitive();
            let types = truncation
                || widths
                || same_type
                || (cast.is_runtime() && self.enabled(cast.range, &cast_lossless::LINT));
            let boolean = self
                .enabled(cast.range, &cast_lossless::LINT)
                .then(|| {
                    cast.boolean_question(
                        self.package.settings.msrv.as_deref(),
                        self.visit
                            .target
                            .package
                            .rust_version
                            .as_ref()
                            .map(|version| (version.major, version.minor)),
                    )
                })
                .flatten();
            types
                .then(|| cast.asks())
                .into_iter()
                .flatten()
                .chain(boolean)
                .chain(same_type.then(|| cast.binding_question()).flatten())
                .chain(unnecessary.then(|| cast.raw_pointer_question()).flatten())
                .chain(
                    same_type
                        .then(|| cast.unnecessary_cast_source_question())
                        .flatten(),
                )
                .chain(
                    same_type
                        .then(|| cast.integer_to_float_literal_question())
                        .flatten(),
                )
                .chain(truncation.then(|| {
                    cast_possible_truncation::operand_question(cast, self.profile.casts())
                }))
        });
        let enum_casts = file.lossless_casts.iter().flat_map(|cast| {
            use whippy_resolved_rules::cast_enum_truncation::Source;
            [Source::Variant, Source::Value]
                .into_iter()
                .filter_map(move |source| {
                    self.enabled(cast.range, source.lint())
                        .then(|| source.question(cast))
                        .flatten()
                })
        });
        let function_item_casts = file
            .function_item_casts
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_syntax_rules::function_item_cast::LINT)
            })
            .map(whippy_syntax_rules::function_item_cast::Site::question);
        let tuple_array_conversions = file
            .tuple_array_conversions
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_syntax_rules::tuple_array_conversions::LINT,
                    )
            })
            .map(whippy_syntax_rules::tuple_array_conversions::Site::question);
        let function_casts = file
            .function_casts
            .iter()
            .filter(|site| every || site.lints().any(|lint| self.enabled(site.range, lint)))
            .map(whippy_syntax_rules::function_cast::Site::question);
        let enum_discriminants = file
            .enum_discriminants
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_syntax_rules::enum_clike_unportable_variant::LINT,
                    )
            })
            .map(whippy_syntax_rules::enum_clike_unportable_variant::Site::question);
        let redundant_pub_crate = file
            .redundant_pub_crate
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_syntax_rules::redundant_pub_crate::LINT)
            })
            .map(whippy_syntax_rules::redundant_pub_crate::Site::question);
        let sign_loss = file
            .lossless_casts
            .iter()
            .filter(|cast| self.enabled(cast.range, &whippy_resolved_rules::cast_sign_loss::LINT))
            .map(|cast| {
                whippy_resolved_rules::cast_sign_loss::question(cast, self.profile.casts())
            });
        let bit_widths = file.mismatched_bit_widths.iter();
        let mismatched_bit_widths = bit_widths
            .clone()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_resolved_rules::mismatched_bit_width_type::LINT,
                    )
            })
            .filter_map(|site| {
                site.question(
                    self.package.settings.msrv.as_deref(),
                    self.visit
                        .target
                        .package
                        .rust_version
                        .as_ref()
                        .map(|v| (v.major, v.minor)),
                )
            });
        let manual_bit_widths = bit_widths
            .filter(|site| {
                every || self.enabled(site.range, &whippy_resolved_rules::manual_bit_width::LINT)
            })
            .filter_map(|site| {
                site.manual_question(
                    self.package.settings.msrv.as_deref(),
                    self.visit
                        .target
                        .package
                        .rust_version
                        .as_ref()
                        .map(|v| (v.major, v.minor)),
                )
            });
        let non_zero_suggestions = file
            .non_zero_suggestions
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_resolved_rules::non_zero_suggestions::LINT,
                    )
            })
            .map(|site| site.question());
        let unnecessary_fallible_conversions = file
            .unnecessary_fallible_conversions
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_resolved_rules::unnecessary_fallible_conversions::LINT,
                    )
            })
            .flat_map(|site| site.asks());
        let needless_nonzero_get = file
            .needless_nonzero_get
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_resolved_rules::needless_nonzero_get::LINT,
                    )
            })
            .flat_map(|site| site.asks());
        let manual_bits = file
            .manual_bits
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_syntax_rules::manual_bits::LINT)
            })
            .map(|site| site.ask());
        let useless_nonzero = file
            .useless_nonzero
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_syntax_rules::useless_nonzero_new_unchecked::LINT,
                    )
            })
            .flat_map(|site| site.asks());
        let nonnull_box_conversions = file
            .nonnull_box_conversions
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_syntax_rules::nonnull_unchecked_on_box_ptr::LINT,
                    )
            })
            .flat_map(|site| site.asks());
        let manual_finite = file
            .manual_finite
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_syntax_rules::manual_is_finite::LINT)
            })
            .flat_map(|site| site.asks());
        let manual_infinite = file
            .manual_infinite
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_syntax_rules::manual_is_infinite::LINT)
            })
            .flat_map(|site| site.asks());
        let manual_isolate = file
            .manual_isolate
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_syntax_rules::manual_isolate_lowest_one::LINT,
                    )
            })
            .flat_map(|site| site.asks());
        let divisions = file
            .divisions
            .iter()
            .filter(|division| {
                every
                    || self.enabled(
                        division.range,
                        &whippy_resolved_rules::integer_division::LINT,
                    )
            })
            .flat_map(whippy_resolved_rules::integer_division::Division::asks);
        let error_mappings = file
            .error_mappings
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_resolved_rules::map_err_ignore::LINT)
            })
            .map(|site| site.question());
        let character_casts = file
            .character_casts
            .iter()
            .filter(|cast| self.enabled(cast.range, &whippy_syntax_rules::char_lit_as_u8::LINT))
            .map(whippy_syntax_rules::char_lit_as_u8::Cast::ask);
        let format_literals = file
            .format_literals
            .iter()
            .filter(|format| self.format_literals(format))
            .map(crate::format_literals::FormatLiterals::ask);
        let division_assertions = file
            .division_assertions
            .iter()
            .filter(|assertion| {
                every
                    || self.enabled(
                        assertion.range,
                        &whippy_resolved_rules::integer_division::LINT,
                    )
            })
            .map(|assertion| assertion.question());
        let debug_assertions = file
            .debug_assertions
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_resolved_rules::debug_assert_with_mut_call::LINT,
                    )
            })
            .map(|site| site.question());
        let duration_units = file
            .duration_units
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_resolved_rules::duration_suboptimal_units::LINT,
                    )
            })
            .flat_map(whippy_resolved_rules::duration_suboptimal_units::Site::asks);
        let wrapped_bool_guards = file
            .wrapped_bool_guards
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_syntax_rules::needless_bool::LINT)
            })
            .map(whippy_syntax_rules::needless_bool::WrappedGuard::asks);
        let duration_subsecs = file
            .duration_subsecs
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_resolved_rules::duration_subsec::LINT)
            })
            .flat_map(whippy_resolved_rules::duration_subsec::Site::asks);
        let time_subtractions = file
            .time_subtractions
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_resolved_rules::unchecked_time_subtraction::LINT,
                    )
            })
            .flat_map(whippy_resolved_rules::unchecked_time_subtraction::Site::asks);
        let ip_constants = file
            .ip_constants
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_resolved_rules::ip_constant::LINT)
            })
            .map(whippy_resolved_rules::ip_constant::Site::question);
        let const_is_empty = file
            .const_is_empty
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_resolved_rules::const_is_empty::LINT)
            })
            .flat_map(whippy_resolved_rules::const_is_empty::Site::questions);
        let manual_hash_ones = file
            .manual_hash_ones
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_resolved_rules::manual_hash_one::LINT)
            })
            .flat_map(whippy_resolved_rules::manual_hash_one::Site::asks);
        let thread_local_initializers = file
            .thread_local_initializers
            .iter()
            .filter(|site| {
                every
                    || self.enabled(
                        site.range,
                        &whippy_resolved_rules::missing_const_for_thread_local::LINT,
                    )
            })
            .flat_map(whippy_resolved_rules::missing_const_for_thread_local::Site::questions);
        let drop_non_drops = file
            .drop_non_drops
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_resolved_rules::drop_non_drop::LINT)
            })
            .flat_map(whippy_resolved_rules::drop_non_drop::Site::asks);
        let drop_bounds = file
            .drop_bounds
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_resolved_rules::drop_bounds::LINT)
            })
            .map(whippy_resolved_rules::drop_bounds::Site::question);
        let dyn_drops = file
            .dyn_drops
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_resolved_rules::dyn_drop::LINT)
            })
            .flat_map(whippy_resolved_rules::dyn_drop::Site::asks);
        let forget_non_drops = file
            .forget_non_drops
            .iter()
            .filter(|site| {
                every || self.enabled(site.range, &whippy_resolved_rules::forget_non_drop::LINT)
            })
            .flat_map(whippy_resolved_rules::forget_non_drop::Site::asks);
        let operations = file
            .arithmetic
            .iter()
            .filter(|operation| {
                (!operation.is_macro_expansion() || file.template_arithmetic)
                    && self.arithmetic()
                    && (every || self.enabled(operation.range, &whippy_arithmetic_rules::LINT))
            })
            .flat_map(|operation| {
                operation.asks(&self.package.settings.arithmetic_side_effects_allowed)
            });
        let float_arithmetic = file
            .float_arithmetic
            .iter()
            .filter(|operation| {
                every
                    || self.enabled(
                        operation.range,
                        &whippy_arithmetic_rules::float_arithmetic::LINT,
                    )
            })
            .flat_map(whippy_arithmetic_rules::float_arithmetic::Operation::asks);
        let private_functions = !file.invocations.is_empty() && self.private_functions();
        let explicit_writes = file
            .explicit_writes
            .iter()
            .copied()
            .filter(|range| self.explicit_write(*range))
            .map(whippy_invocation_rules::explicit_write::ask);
        let format_questions = file.invocations.iter().flat_map(|invocation| {
            invocation.format_questions(move |range, lint| {
                if lint.name == whippy_invocation_rules::explicit_write::LINT.name {
                    self.explicit_write(range)
                } else {
                    self.enabled(range, lint)
                }
            })
        });
        let invocations = file.invocations.iter().filter_map(|invocation| {
            let enabled = |lint: &whippy_levels::Lint<'_>| {
                if lint.name
                    == whippy_invocation_rules::named_arguments_used_positionally::LINT.name
                {
                    self.crate_context
                        .preview(invocation.range, &self.package.levels, lint)
                        != whippy_scopes::Decision::Set(whippy_levels::Level::Allow)
                } else {
                    self.enabled(invocation.range, lint)
                }
            };
            let inside = every
                || self.template_casts(invocation)
                || self.template_fields(invocation)
                || (!self.package.settings.disallowed_macros.is_empty()
                    && self.disallowed_macro_enabled(invocation))
                || (invocation.mentions_unwrap
                    && (enabled(&whippy_method_rules::unwrap_used::LINT)
                        || enabled(&whippy_method_rules::expect_used::LINT)));
            let named = (private_functions && self.includes(invocation.range))
                || enabled(&whippy_invocation_rules::panic::LINT)
                || enabled(&whippy_invocation_rules::unimplemented::LINT)
                || enabled(&whippy_invocation_rules::unreachable::LINT)
                || enabled(&whippy_invocation_rules::missing_assert_message::LINT)
                || enabled(&whippy_invocation_rules::todo::LINT)
                || enabled(&whippy_invocation_rules::dbg_macro::LINT)
                || enabled(&whippy_invocation_rules::print_stdout::LINT)
                || enabled(&whippy_invocation_rules::print_stderr::LINT)
                || whippy_invocation_rules::format_targets(invocation, enabled)
                    .next()
                    .is_some();
            (inside || named).then(|| invocation.ask(inside))
        });
        let settings = &self.package.settings;
        let references = self.references(settings);
        let discards = file
            .discards
            .iter()
            .filter(|discard| {
                self.enabled(
                    discard.range,
                    &whippy_resolved_rules::let_underscore_must_use::LINT,
                )
            })
            .map(|discard| whippy_resolved_rules::let_underscore_must_use::question(*discard));
        let unused_results = file
            .unused_results
            .iter()
            .filter(|site| self.enabled(site.range, &whippy_resolved_rules::unused_must_use::LINT))
            .flat_map(|site| whippy_resolved_rules::unused_must_use::questions(*site));
        let clonings = file
            .clonings
            .iter()
            .filter(|cloning| {
                self.enabled(cloning.range, &whippy_resolved_rules::clone_on_copy::LINT)
            })
            .map(|cloning| whippy_resolved_rules::clone_on_copy::question(*cloning));
        let method_forwarding = file
            .method_forwarding
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::redundant_closure_for_method_calls::LINT,
                )
            })
            .map(|site| site.question());
        let forwarding = file
            .forwarding
            .iter()
            .filter(|site| {
                self.enabled(site.range, &whippy_resolved_rules::redundant_closure::LINT)
            })
            .map(|site| site.question(self.profile.forwarding()));
        let borrows = file
            .borrows
            .iter()
            .filter(|site| self.enabled(site.range, &whippy_resolved_rules::needless_borrow::LINT))
            .map(whippy_resolved_rules::needless_borrow::Borrow::question);
        let volatile_records = file
            .volatile_records
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::volatile_composites::LINT,
                )
            })
            .map(whippy_resolved_rules::volatile_composites::Site::question);
        let iterator_filters = file
            .iterator_filters
            .iter()
            .filter(|site| self.enabled(site.range, site.lint()))
            .map(whippy_resolved_rules::iter_filter::Site::question);
        let integer_casts = file
            .integer_casts
            .iter()
            .filter(|site| {
                self.enabled(site.range, &whippy_resolved_rules::needless_type_cast::LINT)
            })
            .map(whippy_resolved_rules::needless_type_cast::Site::target_question);
        let numeric_fallbacks = file
            .numeric_fallbacks
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::default_numeric_fallback::LINT,
                )
            })
            .map(|site| site.question(self.profile.numeric_closures()));
        let explicit_iter_loops = file
            .explicit_iter_loops
            .iter()
            .filter(|site| {
                self.enabled(site.range, &whippy_resolved_rules::explicit_iter_loop::LINT)
            })
            .map(|site| {
                site.question(
                    self.package.settings.msrv.as_deref(),
                    self.visit
                        .target
                        .package
                        .rust_version
                        .as_ref()
                        .map(|version| (version.major, version.minor)),
                )
            });
        let iterator_maps = file
            .iterator_maps
            .iter()
            .filter(|site| self.enabled(site.range, site.lint))
            .map(whippy_resolved_rules::iterator_map_site::Site::question);
        let needless_for_each = file
            .needless_for_each
            .iter()
            .filter(|site| {
                self.enabled(site.range, &whippy_resolved_rules::needless_for_each::LINT)
            })
            .map(whippy_resolved_rules::needless_for_each::Site::question);
        let map_fallbacks = file
            .map_fallbacks
            .iter()
            .filter(|site| self.map_fallback(site))
            .map(whippy_resolved_rules::map_unwrap_or::MapFallback::question);
        let identity_conversions = file
            .identity_conversions
            .iter()
            .filter(|site| {
                self.enabled(site.range, &whippy_resolved_rules::useless_conversion::LINT)
            })
            .map(whippy_resolved_rules::useless_conversion::Conversion::question);
        let duplicated_trait_bounds = file
            .duplicated_trait_bounds
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::trait_duplication_in_bounds::LINT,
                )
            })
            .map(whippy_resolved_rules::trait_duplication_in_bounds::Site::question);
        let by_value = file
            .by_value
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::needless_pass_by_value::LINT,
                )
            })
            .map(|site| whippy_resolved_rules::needless_pass_by_value::question(*site));
        let needless_mutable_vec_references = file
            .needless_mutable_vec_references
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::needless_pass_by_ref_mut::LINT,
                )
            })
            .map(|site| whippy_resolved_rules::needless_pass_by_ref_mut::question(*site));
        let stability = file
            .stability_sites
            .iter()
            .filter(|site| {
                !file.in_test_scope(site.range)
                    && self.enabled(site.range, &whippy_resolved_rules::incompatible_msrv::LINT)
            })
            .map(whippy_resolved_rules::incompatible_msrv::Site::ask);
        let equatable_lets = file
            .equatable_lets
            .iter()
            .filter(|site| {
                self.enabled(site.range(), &whippy_resolved_rules::equatable_if_let::LINT)
            })
            .flat_map(whippy_resolved_rules::equatable_if_let::Site::asks);
        let pattern_type_mismatches = file
            .pattern_type_mismatches
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range(),
                    &whippy_resolved_rules::pattern_type_mismatch::LINT,
                )
            })
            .flat_map(whippy_resolved_rules::pattern_type_mismatch::Site::asks);
        let underscore_binding_uses = file
            .underscore_binding_uses
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range(),
                    &whippy_resolved_rules::used_underscore_binding::LINT,
                )
            })
            .flat_map(whippy_resolved_rules::used_underscore_binding::Site::asks);
        let wildcards = file
            .matches
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::wildcard_enum_match_arm::LINT,
                ) || self.enabled(
                    site.range,
                    &whippy_resolved_rules::match_wildcard_for_single_variants::LINT,
                )
            })
            .map(|site| whippy_resolved_rules::wildcard_enum_match_arm::question(*site));
        let matches = file
            .matches
            .iter()
            .filter(|site| self.enabled(site.range, &whippy_resolved_rules::match_same_arms::LINT))
            .map(|site| whippy_resolved_rules::match_same_arms::question(*site));
        let computing = file
            .computing
            .iter()
            .filter(|site| {
                self.enabled(site.name, &whippy_resolved_rules::must_use_candidate::LINT)
            })
            .map(|site| whippy_resolved_rules::must_use_candidate::question(*site));
        let enumerations = file
            .enumerations
            .iter()
            .filter(|site| {
                self.enabled(site.range, &whippy_resolved_rules::large_enum_variant::LINT)
            })
            .map(|site| whippy_resolved_rules::large_enum_variant::question(*site));
        let drops = self
            .calls_named("drop")
            .filter(|site| {
                !site.drop_exempt_match_arm
                    && self.enabled(
                        site.range,
                        &whippy_resolved_rules::dropping_copy_types::LINT,
                    )
            })
            .map(whippy_resolved_rules::dropping_copy_types::question);
        let drop_in_place_references = self
            .calls_named("drop_in_place")
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::dropping_references::LINT,
                )
            })
            .map(whippy_resolved_rules::dropping_references::question);
        let dropping_references = self
            .calls_named("drop")
            .filter(|site| !site.drop_exempt_match_arm)
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::dropping_references::LINT,
                )
            })
            .map(whippy_resolved_rules::dropping_references::question);
        let forgetting_references = self
            .calls_named("forget")
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::forgetting_references::LINT,
                )
            })
            .map(whippy_resolved_rules::forgetting_references::question);
        let forgetting_copy_types = self
            .calls_named("forget")
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::forgetting_copy_types::LINT,
                )
            })
            .map(whippy_resolved_rules::forgetting_copy_types::question);
        let unused_allocations = self
            .calls_named("new")
            .filter(|site| {
                self.enabled(site.range, &whippy_resolved_rules::unused_allocation::LINT)
            })
            .map(whippy_resolved_rules::unused_allocation::question);
        let panics = self
            .calls_named("panic_any")
            .filter(|site| self.enabled(site.range, &whippy_invocation_rules::panic::LINT))
            .map(|site| whippy_invocation_rules::panic::question(site.range));
        let mut questions: Vec<Ask> = calls
            .chain(duration_subsecs)
            .chain(time_subtractions)
            .chain(duration_units)
            .chain(wrapped_bool_guards)
            .chain(const_is_empty)
            .chain(ip_constants)
            .chain(manual_hash_ones)
            .chain(thread_local_initializers)
            .chain(drop_non_drops)
            .chain(drop_bounds)
            .chain(dyn_drops)
            .chain(forget_non_drops)
            .chain(panics)
            .chain(drops)
            .chain(dropping_references)
            .chain(drop_in_place_references)
            .chain(forgetting_references)
            .chain(forgetting_copy_types)
            .chain(unused_allocations)
            .chain(unused_results)
            .chain(
                file.indexing
                    .iter()
                    .filter(|site| {
                        self.indexing(site)
                            || self.string_slice(site)
                            || self.out_of_bounds_indexing(site)
                    })
                    .map(whippy_resolved_rules::indexing_slicing::Access::ask),
            )
            .chain(
                file.object_lifetimes
                    .iter()
                    .filter(|site| {
                        self.enabled(site.range, &whippy_syntax_rules::needless_lifetimes::LINT)
                    })
                    .map(whippy_syntax_rules::needless_lifetimes::Object::question),
            )
            .chain(
                file.updates
                    .iter()
                    .filter(|site| {
                        self.enabled(site.range, &whippy_resolved_rules::needless_update::LINT)
                    })
                    .map(whippy_resolved_rules::needless_update::Update::question),
            )
            .chain(
                file.unnecessary_struct_initializations
                    .iter()
                    .filter(|site| {
                        self.enabled(
                            site.range,
                            &whippy_resolved_rules::unnecessary_struct_initialization::LINT,
                        )
                    })
                    .flat_map(
                        whippy_resolved_rules::unnecessary_struct_initialization::Site::questions,
                    ),
            )
            .chain(enumerations)
            .chain(computing)
            .chain(
                file.masks
                    .iter()
                    .filter(|site| {
                        every
                            || self.enabled(site.range, &whippy_resolved_rules::bad_bit_mask::LINT)
                            || self.enabled(
                                site.range,
                                &whippy_resolved_rules::ineffective_bit_mask::LINT,
                            )
                    })
                    .flat_map(whippy_resolved_rules::bit_mask::Comparison::asks),
            )
            .collect();
        questions.extend(
            file.regex_sites
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(site.range(), &whippy_syntax_rules::invalid_regex::LINT)
                        || self.enabled(
                            site.range(),
                            &whippy_syntax_rules::regex_creation_in_loops::LINT,
                        )
                })
                .flat_map(whippy_syntax_rules::regex_pattern::Site::asks),
        );
        questions.extend(
            file.dangling_sites
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range(),
                            &whippy_syntax_rules::manual_dangling_ptr::LINT,
                        )
                })
                .map(whippy_syntax_rules::manual_dangling_ptr::Site::question),
        );
        questions.extend(matches
            .chain(
                file.overlaps
                    .iter()
                    .filter(|site| {
                        self.enabled(
                            site.range,
                            &whippy_syntax_rules::match_overlapping_arm::LINT,
                        )
                    })
                    .flat_map(whippy_syntax_rules::match_overlapping_arm::Intervals::asks),
            )
            .chain(file.trailing_arrays.iter()
                .filter(|site| self.enabled(site.range, &whippy_syntax_rules::trailing_empty_array::LINT))
                .map(whippy_syntax_rules::trailing_empty_array::ArrayLength::question))
            .chain(
                file.unit_patterns
                    .iter()
                    .filter(|site| self.enabled(site.range, &whippy_syntax_rules::unneeded_struct_pattern::LINT))
                    .map(whippy_syntax_rules::unneeded_struct_pattern::BracedVariant::question),
            )
            .chain(
                file.reference_matches
                    .iter()
                    .filter(|site| self.enabled(site.range, &whippy_syntax_rules::match_ref_pats::LINT))
                    .filter_map(whippy_syntax_rules::match_ref_pats::ReferenceMatch::question),
            )
            .chain(file.square_addends.iter()
                .filter(|site| self.enabled(site.range, &whippy_syntax_rules::float_powf::LINT))
                .map(whippy_syntax_rules::float_powi::Site::question))
            .chain(file.float_log.iter()
                .filter(|site| self.enabled(site.range, &whippy_syntax_rules::float_powf::LINT))
                .map(whippy_syntax_rules::float_log::Site::question))
            .chain(file.float_mul_add.iter()
                .filter(|site| self.float_mul_add(site))
                .map(whippy_syntax_rules::float_mul_add::Site::question))
            .chain(file.float_abs.iter()
                .filter(|site| self.enabled(site.range, &whippy_syntax_rules::float_powf::LINT) && site.available(
                    self.package.settings.msrv.as_deref(),
                    self.visit.target.package.rust_version.as_ref().map(|version| (version.major, version.minor)),
                ))
                .map(whippy_syntax_rules::float_abs::Site::question))
            .chain(file.redundant_type_annotations.iter()
                .filter(|site| self.enabled(site.range, &whippy_syntax_rules::redundant_type_annotations::LINT))
                .map(whippy_syntax_rules::redundant_type_annotations::Site::question))
            .chain(file.float_angles.iter()
                .filter(|site| self.float_angle(site))
                .map(whippy_syntax_rules::float_angle::Site::question))
            .chain(file.float_powers.iter()
                .filter(|site| {
                    self.enabled(site.range, &whippy_syntax_rules::float_powf::LINT)
                        || self.enabled(site.range, &whippy_syntax_rules::imprecise_flops::LINT)
                })
                .map(whippy_syntax_rules::float_powf::Site::question))
            .chain(file.imprecise_flops.iter()
                .filter(|site| self.enabled(site.range, &whippy_syntax_rules::imprecise_flops::LINT))
                .map(whippy_syntax_rules::imprecise_flops::Site::question))
            .chain(file.min_ident_chars.iter()
                .filter(|site| self.short_identifier(site))
                .filter_map(|site| site.question(self.package.settings.min_ident_chars_lint_trait_impl)))
            .chain(
                file.snake_bindings
                    .iter()
                    .filter(|site| self.enabled(site.range, &whippy_syntax_rules::non_snake_case::LINT))
                    .map(whippy_syntax_rules::non_snake_case::Binding::question),
            )
            .chain(
                file.single_bindings
                    .iter()
                    .filter(|site| self.enabled(site.range, &whippy_syntax_rules::match_single_binding::LINT))
                    .filter_map(whippy_syntax_rules::match_single_binding::SingleBinding::question),
            )
            .chain(
                file.destructuring_matches
                    .iter()
                    .filter(|site| self.enabled(site.range, &whippy_syntax_rules::infallible_destructuring_match::LINT))
                    .map(whippy_syntax_rules::infallible_destructuring_match::Destructuring::question),
            )
            .chain(
                file.let_returns
                    .iter()
                    .filter(|site| self.enabled(site.range(), &whippy_syntax_rules::let_and_return::LINT))
                    .filter_map(whippy_syntax_rules::let_and_return::Site::question),
            )
            .chain(
                file.boolean_matches
                    .iter()
                    .filter(|site| self.enabled(site.range, &whippy_syntax_rules::match_bool::LINT))
                    .filter_map(whippy_syntax_rules::match_bool::BooleanMatch::question),
            )
            .chain(
                file.reversed_ranges
                    .iter()
                    .filter(|site| self.enabled(site.range, &whippy_syntax_rules::reversed_empty_ranges::LINT))
                    .flat_map(whippy_syntax_rules::reversed_empty_ranges::Range::asks),
            )
            .chain(
                file.range_offsets
                    .iter()
                    .filter(|site| self.enabled(site.range, site.lint()))
                    .flat_map(whippy_syntax_rules::range_offset::RangeOffset::asks),
            )
            .chain(wildcards)
            .chain(
                file.records
                    .iter()
                    .filter(|record| self.includes(record.range))
                    .map(crate::record::Record::ask),
            )
        );
        questions.extend(
            file.underscore_items
                .iter()
                .filter(|site| {
                    self.enabled(
                        site.range,
                        &whippy_resolved_rules::used_underscore_items::LINT,
                    )
                })
                .map(whippy_resolved_rules::used_underscore_items::Site::ask),
        );
        questions.extend(
            file.inert_bindings
                .iter()
                .filter(|site| {
                    self.enabled(
                        site.range,
                        &whippy_resolved_rules::no_effect_underscore_binding::LINT,
                    )
                })
                .map(whippy_resolved_rules::no_effect_underscore_binding::Site::ask),
        );
        questions.extend(
            file.record_rests
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::unnecessary_rest_pattern::LINT,
                        )
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::rest_pat_in_fully_bound_structs::LINT,
                        )
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::rest_pattern_accessible_field::LINT,
                        )
                })
                .map(whippy_resolved_rules::unnecessary_rest_pattern::Site::ask),
        );
        questions.extend(
            by_value
            .chain(needless_mutable_vec_references)
            .chain(stability)
            .chain(equatable_lets)
            .chain(pattern_type_mismatches)
            .chain(underscore_binding_uses)
            .chain(references)
            .chain(discards)
            .chain(clonings)
            .chain(method_forwarding)
            .chain(forwarding)
            .chain(borrows)
            .chain(file.borrows.iter()
                .filter(|site| self.enabled(site.range, &whippy_syntax_rules::needless_borrows_for_generic_args::LINT))
                .filter_map(whippy_resolved_rules::needless_borrow::Borrow::generic_question))
            .chain(volatile_records)
            .chain(
                file.mismatching_type_params
                    .iter()
                    .filter(|site| self.enabled(
                        site.range,
                        &whippy_syntax_rules::mismatching_type_param_order::LINT,
                    ))
                    .map(whippy_syntax_rules::mismatching_type_param_order::Site::question),
            )
            .chain(iterator_filters)
            .chain(integer_casts)
            .chain(numeric_fallbacks)
            .chain(map_fallbacks)
            .chain(file.macro_map_fallbacks.iter().filter_map(|site| self.macro_map_fallback(site)))
            .chain(
                file.extractions
                    .iter()
                    .filter(|site| self.enabled(site.range, site.lint))
                    .map(whippy_resolved_rules::extraction::Site::question),
            )
            .chain(identity_conversions)
            .chain(duplicated_trait_bounds)
            .chain(invocations)
            .chain(
                file.derives
                    .iter()
                    .filter(|range| {
                        !self.package.settings.disallowed_macros.is_empty()
                            && self
                                .enabled(**range, &whippy_invocation_rules::disallowed_macros::LINT)
                    })
                    .map(|range| Ask {
                        span: whippy_evidence::Span {
                            start: range.start().into(),
                            end: range.end().into(),
                        },
                        want: whippy_evidence::Want::Expansion,
                    }),
            )
            // An allowed outer type still stops the recursive Clippy type visitor.
            .chain(
                file.option_option
                    .iter()
                    .filter(|site| every || self.includes(site.range))
                    .flat_map(|site| site.questions(&file.renames)),
            )
            .chain(
                file.public_underscore_fields
                    .iter()
                    .filter(|site| every || self.enabled(site.range, &whippy_resolved_rules::pub_underscore_fields::LINT))
                    .map(|site| site.ask(self.profile.underscore_field_markers())),
            )
            .chain(
                file.ref_option_ref
                    .iter()
                    .filter(|site| {
                        every
                            || self
                                .enabled(site.range, &whippy_resolved_rules::ref_option_ref::LINT)
                    })
                    .flat_map(|site| site.question(&file.renames)),
            )
            .chain(
                file.borrowed_box
                    .iter()
                    .filter(|site| every || self.includes(site.range))
                    .flat_map(|site| site.questions(&file.renames)),
            )
            .chain(
                file.box_collection
                    .iter()
                    .filter(|site| every || self.includes(site.range))
                    .flat_map(|site| site.questions(&file.renames)),
            )
            .chain(
                file.linkedlist
                    .iter()
                    .filter(|site| every || self.includes(site.range))
                    .flat_map(|site| site.question(&file.renames)),
            )
            .chain(
                file.vec_box
                    .iter()
                    .filter(|site| every || self.includes(site.range))
                    .flat_map(|site| site.questions(&file.renames)),
            )
            .chain(
                file.implicit_returns
                    .iter()
                    .filter(|site| every || self.enabled(site.range, &whippy_resolved_rules::implicit_return::LINT))
                    .flat_map(|site| site.asks()),
            )
            .chain(
                file.return_and_then
                    .iter()
                    .filter(|site| {
                        every
                            || self.enabled(
                                site.range,
                                &whippy_resolved_rules::return_and_then::LINT,
                            )
                    })
                    .flat_map(whippy_resolved_rules::return_and_then::Site::questions),
            )
            .chain(
                file.rc_buffer
                    .iter()
                    .filter(|site| every || self.enabled(site.range, &whippy_resolved_rules::rc_buffer::LINT))
                    .flat_map(|site| site.questions(&file.renames)),
            )
            .chain(
                file.box_default
                    .iter()
                    .filter(|site| {
                        every || self.enabled(site.range, &whippy_resolved_rules::box_default::LINT)
                    })
                    .map(whippy_resolved_rules::box_default::Site::question),
            ),
        );
        questions.extend(
            file.const_functions
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::missing_const_for_fn::LINT,
                        )
                })
                .flat_map(whippy_resolved_rules::missing_const_for_fn::Site::questions),
        );
        questions.extend(
            imports
                .chain(wildcard_imports)
                .chain(
                    file.parameters
                        .iter()
                        .filter(|p| {
                            every
                                || self
                                    .enabled(p.range, &whippy_syntax_rules::unused_variables::LINT)
                        })
                        .map(whippy_syntax_rules::unused_variables::Parameter::ask),
                )
                .chain(
                    file.unused_locals
                        .iter()
                        .copied()
                        .filter(|range| {
                            every
                                || self
                                    .enabled(*range, &whippy_syntax_rules::unused_variables::LINT)
                        })
                        .map(whippy_syntax_rules::unused_variables::local_question),
                )
                .chain(operations)
                .chain(float_arithmetic)
                .chain(
                    file.equal_operands
                        .iter()
                        .filter(|site| {
                            every || self.enabled(site.range, &whippy_resolved_rules::eq_op::LINT)
                        })
                        .filter_map(whippy_resolved_rules::eq_op::Operation::ask),
                )
                .chain(
                    file.booleans
                        .iter()
                        .filter(|site| every || self.boolean(site))
                        .flat_map(whippy_syntax_rules::boolean_expression::Site::asks),
                )
                .chain(casts)
                .chain(
                    file.counters
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_resolved_rules::explicit_counter_loop::LINT,
                                )
                        })
                        .flat_map(whippy_resolved_rules::explicit_counter_loop::Site::questions),
                )
                .chain(
                    file.abs_casts
                        .iter()
                        .filter(|site| {
                            !site.cast.has_macro_tokens()
                                && (every
                                    || self.enabled(
                                        site.cast.range,
                                        &whippy_resolved_rules::cast_abs_to_unsigned::LINT,
                                    ))
                        })
                        .flat_map(|site| site.cast.asks()),
                )
                .chain(
                    file.cast_edits
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_resolved_rules::unnecessary_cast::LINT,
                                )
                        })
                        .map(|site| site.question),
                )
                .chain(divisions)
                .chain(
                    file.printed_pointers
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range(),
                                    &whippy_syntax_rules::not_unsafe_ptr_arg_deref::LINT,
                                )
                        })
                        .map(whippy_syntax_rules::printed_pointer::Site::ask),
                )
                .chain(
                    file.remainders
                        .iter()
                        .filter(|site| {
                            every
                                || self
                                    .enabled(site.range, &whippy_resolved_rules::modulo_one::LINT)
                        })
                        .flat_map(|site| site.asks()),
                )
                .chain(
                    file.adjusted_comparisons
                        .iter()
                        .filter(|site| {
                            every
                                || self
                                    .enabled(site.range, &whippy_resolved_rules::int_plus_one::LINT)
                        })
                        .flat_map(|site| site.asks()),
                )
                .chain(
                    file.float_literals
                        .iter()
                        .copied()
                        .filter(|site| {
                            every || site.lints().any(|lint| self.enabled(site.range, lint))
                        })
                        .map(whippy_resolved_rules::float_literal::Inferred::ask),
                )
                .chain(
                    file.float_comparisons
                        .iter()
                        .copied()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_resolved_rules::float_equality_without_abs::LINT,
                                )
                        })
                        .flat_map(
                            whippy_resolved_rules::float_equality_without_abs::Comparison::asks,
                        ),
                )
                .chain(
                    file.manual_logs
                        .iter()
                        .filter(|site| {
                            every
                                || self
                                    .enabled(site.range, &whippy_resolved_rules::manual_ilog2::LINT)
                        })
                        .map(|site| site.question()),
                )
                .chain(
                    file.explicit_clones
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_resolved_rules::expl_impl_clone_on_copy::LINT,
                                )
                                || self.context.pending().any(|target| {
                                    target.name
                                        == whippy_resolved_rules::expl_impl_clone_on_copy::LINT.name
                                })
                        })
                        .map(|site| site.ask()),
                )
                .chain(
                    file.slice_bindings
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_resolved_rules::index_refutable_slice::LINT,
                                )
                        })
                        .map(|site| site.question()),
                )
                .chain(
                    file.strict_float_sites
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(site.range, &whippy_resolved_rules::float_cmp::LINT)
                        })
                        .map(|site| site.question()),
                )
                .chain(
                    file.float_const_comparisons
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_resolved_rules::float_cmp_const::LINT,
                                )
                        })
                        .flat_map(whippy_resolved_rules::float_cmp_const::Comparison::asks),
                )
                .chain(
                    file.nan_comparisons
                        .iter()
                        .copied()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_resolved_rules::invalid_nan_comparisons::LINT,
                                )
                        })
                        .flat_map(whippy_resolved_rules::invalid_nan_comparisons::Comparison::asks),
                )
                .chain(character_casts)
                .chain(format_literals)
                .chain(sign_loss)
                .chain(mismatched_bit_widths)
                .chain(manual_bit_widths)
                .chain(non_zero_suggestions)
                .chain(unnecessary_fallible_conversions)
                .chain(needless_nonzero_get)
                .chain(manual_bits)
                .chain(useless_nonzero)
                .chain(nonnull_box_conversions)
                .chain(manual_finite)
                .chain(manual_infinite)
                .chain(manual_isolate)
                .chain(
                    file.rotations
                        .iter()
                        .filter(|site| {
                            every
                                || self
                                    .enabled(site.range, &whippy_syntax_rules::manual_rotate::LINT)
                        })
                        .flat_map(whippy_syntax_rules::manual_rotate::Site::questions),
                )
                .chain(enum_casts)
                .chain(function_casts)
                .chain(function_item_casts)
                .chain(tuple_array_conversions)
                .chain(enum_discriminants)
                .chain(redundant_pub_crate)
                .chain(
                    file.question_mark_wrappings
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_syntax_rules::needless_question_mark::LINT,
                                )
                        })
                        .map(|site| site.question()),
                )
                .chain(error_mappings)
                .chain(division_assertions)
                .chain(debug_assertions)
                .chain(
                    file.operator_references
                        .iter()
                        .filter(|site| {
                            every || self.enabled(site.range, &whippy_syntax_rules::op_ref::LINT)
                        })
                        .map(whippy_syntax_rules::op_ref::TypedSite::question),
                )
                .chain(
                    file.typed_assign_ops
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_syntax_rules::assign_op_pattern::LINT,
                                )
                        })
                        .map(whippy_syntax_rules::assign_op_pattern::TypedSite::question),
                )
                .chain(
                    file.multiple_unsafe_ops
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_syntax_rules::multiple_unsafe_ops_per_block::LINT,
                                )
                        })
                        .map(whippy_syntax_rules::multiple_unsafe_ops_per_block::Site::question),
                )
                .chain(
                    file.branch_question_returns
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_syntax_rules::needless_return_with_question_mark::LINT,
                                )
                        })
                        .map(
                            whippy_syntax_rules::needless_return_with_question_mark::Site::question,
                        ),
                )
                .chain(
                    file.temporary_swaps
                        .iter()
                        .filter(|site| {
                            every
                                || self.enabled(
                                    site.range,
                                    &whippy_syntax_rules::swap_with_temporary::LINT,
                                )
                        })
                        .map(whippy_syntax_rules::swap_with_temporary::Site::question),
                )
                .chain(file.calls.iter().copied().filter(|_| every)),
        );
        questions.extend(
            file.redundant_allocations
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::redundant_allocation::LINT,
                        )
                })
                .flat_map(whippy_resolved_rules::redundant_allocation::Site::questions),
        );
        questions.extend(
            file.interior_const_declarations
                .iter()
                .filter(|declaration| {
                    every
                        || self.enabled(
                            declaration.range,
                            &whippy_resolved_rules::declare_interior_mutable_const::LINT,
                        )
                })
                .flat_map(whippy_resolved_rules::declare_interior_mutable_const::Site::questions),
        );
        questions.extend(
            file.interior_const_borrows
                .iter()
                .filter(|site| {
                    (site.likely_constant()
                        || file
                            .interior_const_declarations
                            .iter()
                            .any(|declaration| site.names_constant(&declaration.name)))
                        && (every
                            || self.enabled(
                                site.range,
                                &whippy_resolved_rules::borrow_interior_mutable_const::LINT,
                            ))
                })
                .map(whippy_resolved_rules::borrow_interior_mutable_const::Site::question),
        );
        questions.extend(
            file.large_result_errors
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(site.range, &whippy_resolved_rules::result_large_err::LINT)
                })
                .flat_map(whippy_resolved_rules::result_large_err::Site::questions),
        );
        questions.extend(
            file.unit_result_errors
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::result_unit_err::LINT)
                })
                .flat_map(whippy_resolved_rules::result_unit_err::Site::questions),
        );
        questions.extend(
            file.mutable_key_types
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(site.range, &whippy_resolved_rules::mutable_key_type::LINT)
                })
                .flat_map(|site| site.questions(&file.renames)),
        );
        questions.extend(
            file.complexity
                .constants
                .iter()
                .filter(|site| {
                    every
                        || self
                            .enabled(site.range, &whippy_resolved_rules::large_const_arrays::LINT)
                })
                .flat_map(|site| site.questions(settings.array_size_threshold)),
        );
        questions.extend(
            file.trait_impls
                .iter()
                .filter(|site| {
                    crate::trait_impls::active(self, site)
                        && (every
                            || site.uses_derive_location()
                            || self.enabled(site.active_range(), site.lint))
                })
                .flat_map(|site| std::iter::once(site.ask()).chain(site.edit_question())),
        );
        questions.extend(
            file.iter_without_into_iter
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::iter_without_into_iter::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(file.control_flow.asks(self, every));
        questions.extend(file.maybe_flow.asks(
            |range| {
                use whippy_syntax_rules::manual_map::UnitPolicy;
                if every || !self.enabled(range, &whippy_resolved_rules::option_map_unit_fn::LINT) {
                    UnitPolicy::AllowMap
                } else {
                    UnitPolicy::SuppressMap
                }
            },
            |range, lint| every || self.enabled(range, lint),
        ));
        questions.extend(file.flow_checks.asks(self, every));
        let manifest_msrv = self
            .visit
            .target
            .package
            .rust_version
            .as_ref()
            .map(|version| (version.major, version.minor));
        questions.extend(
            file.operators
                .iter()
                .filter(|site| {
                    site.supports_msrv(self.package.settings.msrv.as_deref(), manifest_msrv)
                })
                .flat_map(|site| site.asks(|range, lint| every || self.enabled(range, lint))),
        );
        questions.extend(crate::iterator_steps::asks(self, every));
        questions.extend(
            file.typed_else
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_syntax_rules::redundant_else::LINT)
                })
                .flat_map(whippy_syntax_rules::redundant_else::Typed::questions),
        );
        questions.extend(
            file.diverging_sub_expressions
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_syntax_rules::diverging_sub_expression::LINT,
                        )
                })
                .map(whippy_syntax_rules::diverging_sub_expression::Site::question),
        );
        questions.extend(
            file.if_let_mutex
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::if_let_mutex::LINT)
                })
                .flat_map(whippy_resolved_rules::if_let_mutex::Site::questions),
        );
        questions.extend(
            file.let_underscore_lock
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::let_underscore_lock::LINT,
                        )
                })
                .map(whippy_resolved_rules::let_underscore_lock::Site::question),
        );
        questions.extend(
            file.await_holding_lock
                .iter()
                .filter(|site| {
                    every
                        || self
                            .enabled(site.range, &whippy_resolved_rules::await_holding_lock::LINT)
                })
                .map(whippy_resolved_rules::await_holding_lock::Site::question),
        );
        questions.extend(
            file.await_holding_refcell_ref
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::await_holding_refcell_ref::LINT,
                        )
                })
                .map(whippy_resolved_rules::await_holding_refcell_ref::Site::question),
        );
        questions.extend(
            file.arc_with_non_send_sync
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::arc_with_non_send_sync::LINT,
                        )
                })
                .flat_map(whippy_resolved_rules::arc_with_non_send_sync::Site::asks),
        );
        questions.extend(
            file.readonly_write_lock
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::readonly_write_lock::LINT,
                        )
                })
                .map(whippy_resolved_rules::readonly_write_lock::Site::question),
        );
        questions.extend(
            file.mutex_atomic
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::mutex_atomic::ATOMIC_LINT,
                        )
                        || self.enabled(site.range, &whippy_resolved_rules::mutex_integer::LINT)
                })
                .map(whippy_resolved_rules::mutex_atomic::Site::question),
        );
        questions.extend(
            file.mut_mutex_lock
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::mut_mutex_lock::LINT)
                })
                .flat_map(whippy_resolved_rules::mut_mutex_lock::Site::questions),
        );
        questions.extend(iterator_maps);
        questions.extend(needless_for_each);
        questions.extend(explicit_iter_loops);
        questions.extend(
            file.delayed_clones
                .iter()
                .filter(|clone| self.enabled(clone.site.range, clone.site.lint))
                .map(|clone| clone.site.question()),
        );
        questions.extend(
            file.option_transforms
                .iter()
                .filter(|site| {
                    every
                        || (self.enabled(site.range, site.lint)
                            && self.option_transform_available(site))
                })
                .flat_map(whippy_resolved_rules::option_transform::Site::questions),
        );
        questions.extend(
            file.or_fun_calls
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::or_fun_call::LINT)
                })
                .flat_map(whippy_resolved_rules::or_fun_call::Site::questions),
        );
        questions.extend(
            file.assigning_clones
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(site.range, &whippy_resolved_rules::assigning_clones::LINT)
                })
                .map(|site| site.question()),
        );
        questions.extend(
            file.owned_views
                .iter()
                .filter(|site| every || self.enabled(site.range, site.lint))
                .flat_map(whippy_resolved_rules::option_transform::Site::questions),
        );
        questions.extend(
            file.redundant_clones
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::redundant_clone::LINT)
                })
                .map(whippy_resolved_rules::redundant_clone::Site::ask),
        );
        questions.extend(
            file.create_dirs
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::create_dir::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.deref_methods
                .iter()
                .filter(|s| {
                    every
                        || self.enabled(
                            s.range,
                            &whippy_resolved_rules::explicit_deref_methods::LINT,
                        )
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.unwrap_in_result_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::unwrap_in_result::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.assertions_on_result_states_sites
                .iter()
                .filter(|s| {
                    every
                        || self.enabled(
                            s.range,
                            &whippy_resolved_rules::assertions_on_result_states::LINT,
                        )
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.try_err_sites
                .iter()
                .filter(|s| every || self.enabled(s.range, &whippy_resolved_rules::try_err::LINT))
                .map(|s| s.question()),
        );
        questions.extend(
            file.single_call_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::single_call_fn::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.semicolon_sites
                .iter()
                .filter(|s| {
                    every
                        || self
                            .enabled(s.range, &whippy_resolved_rules::unnecessary_semicolon::LINT)
                })
                .flat_map(|s| s.asks()),
        );
        questions.extend(
            file.capacity_zero_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::with_capacity_zero::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.unused_peekable_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::unused_peekable::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.same_name_method_sites
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(site.range, &whippy_resolved_rules::same_name_method::LINT)
                })
                .map(|site| site.question()),
        );
        questions.extend(
            file.iter_on_single_items_sites
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::iter_on_single_items::LINT,
                        )
                })
                .map(|site| site.question()),
        );
        questions.extend(
            file.iter_on_empty_collections_sites
                .iter()
                .filter(|s| {
                    every
                        || self.enabled(
                            s.range,
                            &whippy_resolved_rules::iter_on_empty_collections::LINT,
                        )
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.str_to_string_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::str_to_string::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.missing_trait_methods_sites
                .iter()
                .filter(|s| {
                    every
                        || self
                            .enabled(s.range, &whippy_resolved_rules::missing_trait_methods::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.comparison_chain_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::comparison_chain::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.iter_with_drain_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::iter_with_drain::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.while_float_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::while_float::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.manual_instant_elapsed_sites
                .iter()
                .filter(|s| {
                    every
                        || self.enabled(
                            s.range,
                            &whippy_resolved_rules::manual_instant_elapsed::LINT,
                        )
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.mem_forget_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::mem_forget::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.filetype_is_file_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::filetype_is_file::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.option_as_ref_cloned_sites
                .iter()
                .filter(|s| {
                    every
                        || self.enabled(s.range, &whippy_resolved_rules::option_as_ref_cloned::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.unused_result_ok_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::unused_result_ok::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.exhaustive_items_sites
                .iter()
                .filter(|s| every || self.enabled(s.range, s.lint))
                .map(|s| s.question()),
        );
        if !self.visit.target.target.is_proc_macro() {
            questions.extend(
                file.missing_inline_in_public_items_sites
                    .iter()
                    .filter(|s| {
                        every
                            || self.enabled(
                                s.range,
                                &whippy_resolved_rules::missing_inline_in_public_items::LINT,
                            )
                    })
                    .map(|s| s.question()),
            );
        }
        questions.extend(
            file.filter_map_next_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::filter_map_next::LINT)
                })
                .flat_map(|s| s.asks()),
        );
        questions.extend(
            file.string_lit_chars_any_sites
                .iter()
                .filter(|s| {
                    every
                        || self.enabled(s.range, &whippy_resolved_rules::string_lit_chars_any::LINT)
                })
                .flat_map(|s| s.asks()),
        );
        questions.extend(
            file.rc_mutex_sites
                .iter()
                .filter(|s| every || self.enabled(s.range, &whippy_resolved_rules::rc_mutex::LINT))
                .flat_map(|s| s.asks()),
        );
        questions.extend(
            file.error_impl_error_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::error_impl_error::LINT)
                })
                .flat_map(|s| s.asks()),
        );
        questions.extend(
            file.inefficient_to_string_sites
                .iter()
                .filter(|s| {
                    every
                        || self
                            .enabled(s.range, &whippy_resolved_rules::inefficient_to_string::LINT)
                })
                .flat_map(|s| s.asks()),
        );
        questions.extend(
            file.cmp_owned_sites
                .iter()
                .filter(|s| every || self.enabled(s.range, &whippy_resolved_rules::cmp_owned::LINT))
                .map(|s| s.question()),
        );
        questions.extend(
            file.manual_swap_sites
                .iter()
                .filter(|s| every || self.enabled(s.range, &whippy_syntax_rules::manual_swap::LINT))
                .map(|s| s.question()),
        );
        questions.extend(
            file.empty_drop_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::empty_drop::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.let_underscore_untyped_sites
                .iter()
                .filter(|s| {
                    every
                        || self.enabled(
                            s.range,
                            &whippy_resolved_rules::let_underscore_untyped::LINT,
                        )
                })
                .map(|s| s.question()),
        );
        questions.extend(
            file.panic_in_result_fn_sites
                .iter()
                .filter(|s| {
                    every || self.enabled(s.range, &whippy_resolved_rules::panic_in_result_fn::LINT)
                })
                .map(|s| s.question()),
        );
        questions.extend(crate::ownership::questions(self, every));
        questions.extend(
            file.macro_ranges
                .iter()
                .filter(|site| {
                    every
                        || self
                            .enabled(site.call, &whippy_syntax_rules::manual_range_patterns::LINT)
                })
                .map(whippy_syntax_rules::manual_range_patterns::MacroSite::question),
        );
        questions.extend(
            file.implied_bounds
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::implied_bounds_in_impls::LINT,
                        )
                })
                .flat_map(whippy_resolved_rules::implied_bounds_in_impls::Site::questions),
        );
        questions.extend(
            file.nonnull_macros
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_syntax_rules::nonnull_unchecked_on_box_ptr::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.boxed_returns
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::unnecessary_box_returns::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.reference_bindings
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::ref_binding_to_reference::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.large_arguments
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::large_types_passed_by_value::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.wild_errors
                .iter()
                .filter(|site| {
                    every
                        || self
                            .enabled(site.range, &whippy_resolved_rules::match_wild_err_arm::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.path_pushes
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::pathbuf_init_then_push::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.fallible_conversions
                .iter()
                .filter(|site| {
                    every
                        || self
                            .enabled(site.range, &whippy_resolved_rules::fallible_impl_from::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.possible_infinite_consumers
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::maybe_infinite_iter::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.pointer_alignments
                .iter()
                .filter(|site| {
                    every
                        || self
                            .enabled(site.range, &whippy_resolved_rules::cast_ptr_alignment::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.non_iterator_returns
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::iter_not_returning_iterator::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.self_returns
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::return_self_not_must_use::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.byte_counts
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::naive_bytecount::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.format_collections
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::format_collect::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.option_mappers
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::flat_map_option::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.joined_strings
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(site.range, &whippy_resolved_rules::unnecessary_join::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.rooted_pushes
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::path_buf_push_overwrite::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.direct_file_reads
                .iter()
                .filter(|site| {
                    every
                        || self
                            .enabled(site.range, &whippy_resolved_rules::verbose_file_reads::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.raw_constructors
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::same_length_and_capacity::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.option_parameter_maps
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(site.range, &whippy_resolved_rules::single_option_map::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.any_coercions
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::coerce_container_to_any::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.mixed_accesses
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::mixed_read_write_in_expression::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.guard_scalars
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::significant_drop_in_scrutinee::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.empty_referents
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::uninhabited_references::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.get_unwrap
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::get_unwrap::LINT)
                })
                .flat_map(|site| site.questions()),
        );
        questions.extend(
            file.ref_option
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::ref_option::LINT)
                })
                .flat_map(|site| site.questions()),
        );
        questions.extend(
            file.std_reexport
                .iter()
                .filter(|site| every || self.enabled(site.range, site.lint()))
                .map(|site| site.ask()),
        );
        questions.extend(
            file.print_dbg
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_invocation_rules::dbg_macro::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.boxed_clones
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(site.range, &whippy_resolved_rules::assigning_clones::LINT)
                })
                .map(|site| site.question()),
        );
        questions.extend(
            file.format_clones
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(site.range, &whippy_resolved_rules::assigning_clones::LINT)
                })
                .map(|site| site.question()),
        );
        questions.extend(
            file.implicit_hashers
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::implicit_hasher::LINT)
                })
                .flat_map(|site| site.questions()),
        );
        questions.extend(
            file.debug_fields
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::missing_fields_in_debug::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.guard_lifetimes
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::significant_drop_tightening::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.transmute_layouts
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::transmute_undefined_repr::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.macro_decimals
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::macro_precision::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.str_clone_into
                .iter()
                .filter(|site| {
                    site.supports_msrv(self.package.settings.msrv.as_deref(), manifest_msrv)
                })
                .filter(|site| {
                    every
                        || self.enabled(site.range, &whippy_resolved_rules::assigning_clones::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.async_debug_mut
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::needless_pass_by_ref_mut::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.forwarded
                .iter()
                .filter(|site| every || self.enabled(site.candidate.range, site.candidate.lint))
                .map(|site| site.ask),
        );
        questions.extend(
            file.collect_push
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(site.range, &whippy_resolved_rules::needless_collect::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.borrowed_temporary
                .iter()
                .filter(|site| {
                    every || self.enabled(site.range, &whippy_resolved_rules::redundant_clone::LINT)
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.conditional_assignments
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.declaration,
                            &whippy_resolved_rules::useless_let_if_seq::LINT,
                        )
                })
                .map(|site| site.ask()),
        );
        questions.extend(
            file.bounded_range_indexes
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::needless_range_loop::LINT,
                        )
                })
                .map(whippy_resolved_rules::needless_range_loop::Bounded::question),
        );
        for site in &file.collection_checks {
            let (range, lint) = site.target();
            if every || self.enabled(range, lint) {
                site.ask(
                    &mut questions,
                    self.package.settings.msrv.as_deref(),
                    self.visit
                        .target
                        .package
                        .rust_version
                        .as_ref()
                        .map(|v| (v.major, v.minor)),
                );
            }
        }
        questions.extend(
            file.collection_is_never_read
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::collection_is_never_read::LINT,
                        )
                })
                .map(whippy_resolved_rules::collection_is_never_read::Site::ask),
        );
        questions.extend(explicit_writes);
        questions.extend(format_questions);
        questions.extend(self.vector_questions(every));
        questions.extend(self.memory_questions(every));
        questions.extend(
            file.file_options
                .iter()
                .filter(|site| {
                    let (range, lint) = site.target();
                    every || self.enabled(range, lint)
                })
                .flat_map(whippy_resolved_rules::file_options::Site::questions),
        );
        questions.extend(
            file.strlen_on_c_strings
                .iter()
                .copied()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::strlen_on_c_strings::LINT,
                        )
                })
                .map(whippy_resolved_rules::strlen_on_c_strings::Site::question),
        );
        questions.extend(
            file.system_calls
                .iter()
                .filter(|site| {
                    let (range, lint) = site.target();
                    every || self.enabled(range, lint)
                })
                .flat_map(whippy_resolved_rules::system_calls::Site::questions),
        );
        questions.extend(
            file.file_extension_comparisons
                .iter()
                .filter(|site| {
                    every
                        || self.enabled(
                            site.range,
                            &whippy_resolved_rules::case_sensitive_file_extension_comparisons::LINT,
                        )
                })
                .flat_map(whippy_resolved_rules::case_sensitive_file_extension_comparisons::Site::questions),
        );
        questions.extend(
            file.option_if_let_else
                .iter()
                .filter(|site| {
                    every
                        || self
                            .enabled(site.range, &whippy_resolved_rules::option_if_let_else::LINT)
                })
                .flat_map(whippy_resolved_rules::option_if_let_else::Site::questions),
        );
        questions.extend(
            file.exits
                .iter()
                .filter(|site| {
                    let (range, lint) = site.target();
                    every || self.enabled(range, lint)
                })
                .flat_map(whippy_resolved_rules::exit::Site::questions),
        );
        questions.extend(
            file.pointers
                .iter()
                .copied()
                .filter(|site| every || self.pointer(*site))
                .map(whippy_resolved_rules::pointer_site::Site::question),
        );
        questions.extend(
            file.matching
                .questions(|range, lint| every || self.enabled(range, lint)),
        );
        questions.extend(file.references.iter().filter_map(|reference| {
            let lint = whippy_resolved_rules::endian_bytes::lint(reference.kind, &reference.name)?;
            (every || self.enabled(reference.range, lint)).then(|| reference.ask())
        }));
        questions
    }

    /// What could make an enabled rule report from inside an expansion.
    fn targets(&self, every: bool) -> whippy_evidence::Targets {
        let file = &self.source.facts;
        let names = self
            .package
            .settings
            .disallowed_macros
            .iter()
            .filter_map(|restriction| restriction.path.rsplit("::").next())
            .map(str::to_owned)
            .collect();
        let private_functions = !file.invocations.is_empty() && self.private_functions();
        let invoked = file
            .invocations
            .iter()
            .flat_map(|invocation| {
                whippy_invocation_rules::invoked_targets(|lint| {
                    private_functions || self.enabled(invocation.range, lint)
                })
                .into_iter()
                .chain(whippy_invocation_rules::format_targets(
                    invocation,
                    |lint| self.enabled(invocation.range, lint),
                ))
            })
            .chain(file.collection_checks.iter().filter_map(|site| {
                let crate::collection_checks::Site::SingleRange(single) = site else {
                    return None;
                };
                let name = single.macro_name()?;
                let (range, lint) = site.target();
                self.enabled(range, lint).then_some(name)
            }))
            .chain(
                file.format_literals
                    .iter()
                    .filter(|format| self.format_literals(format))
                    .map(|format| format.name),
            )
            .chain(
                file.result_wrappers
                    .iter()
                    .any(|site| {
                        every
                            || self
                                .enabled(site.range, &whippy_syntax_rules::unnecessary_wraps::LINT)
                    })
                    .then_some(whippy_syntax_rules::unnecessary_wraps::MACROS)
                    .into_iter()
                    .flatten()
                    .copied(),
            )
            .chain(
                file.doc_contracts
                    .seeks_macros(self, every)
                    .then_some(whippy_syntax_rules::missing_panics_doc::MACROS)
                    .into_iter()
                    .flatten()
                    .copied(),
            )
            .map(str::to_owned)
            .collect();
        let unwraps = file.invocations.iter().any(|invocation| {
            invocation.mentions_unwrap
                && (self.enabled(invocation.range, &whippy_method_rules::unwrap_used::LINT)
                    || self.enabled(invocation.range, &whippy_method_rules::expect_used::LINT))
        });
        whippy_evidence::Targets {
            names,
            invoked,
            unwraps,
            template_fields: file
                .invocations
                .iter()
                .any(|invocation| self.template_fields(invocation)),
            template_casts: file
                .invocations
                .iter()
                .any(|invocation| self.template_casts(invocation)),
            template_arithmetic: file.template_arithmetic
                && file.arithmetic.iter().any(|operation| {
                    self.arithmetic()
                        && (every || self.enabled(operation.range, &whippy_arithmetic_rules::LINT))
                        && operation.is_macro_expansion()
                }),
            literal_macros: file
                .operators
                .iter()
                .filter_map(|site| {
                    site.literal_macro_target(|range, lint| every || self.enabled(range, lint))
                        .map(|range| whippy_evidence::Span {
                            start: range.start().into(),
                            end: range.end().into(),
                        })
                })
                .collect(),
            listed: self
                .package
                .settings
                .disallowed_methods
                .iter()
                .chain(&self.package.settings.disallowed_types)
                .chain(&self.package.settings.disallowed_macros)
                .map(|restriction| restriction.path.clone())
                .chain(
                    self.package
                        .settings
                        .disallowed_fields
                        .iter()
                        .filter_map(|restriction| {
                            restriction
                                .path
                                .rsplit_once("::")
                                .map(|(owner, _)| owner.to_owned())
                        }),
                )
                .chain(
                    self.package
                        .settings
                        .await_holding_invalid_types
                        .iter()
                        .map(|restriction| restriction.path.clone()),
                )
                .chain(
                    self.package
                        .settings
                        .enforced_import_renames
                        .iter()
                        .map(|rename| rename.path.clone()),
                )
                .chain(
                    file.references
                        .iter()
                        .any(|reference| {
                            whippy_resolved_rules::endian_bytes::lint(
                                reference.kind,
                                &reference.name,
                            )
                            .is_some_and(|lint| self.enabled(reference.range, lint))
                        })
                        .then(whippy_resolved_rules::endian_bytes::method_paths)
                        .into_iter()
                        .flatten(),
                )
                .collect(),
        }
    }

    pub(crate) fn unit(&self) -> &whippy_evidence::Unit {
        let unit = self.visit.target;
        self.evidence_unit.get_or_init(|| whippy_evidence::Unit {
            package: unit.package.name.to_string(),
            target: unit.target.name.to_owned(),
            mode: match unit.mode {
                whippy_targets::Mode::Normal => whippy_evidence::Mode::Normal,
                whippy_targets::Mode::Test => whippy_evidence::Mode::Test,
            },
            cfg: *blake3::hash(format!("{:?}", unit.options).as_bytes()).as_bytes(),
        })
    }
}
