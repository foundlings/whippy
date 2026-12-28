use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Status {
    Exact,
    Partial { gap: &'static str },
    Unsupported { gap: &'static str },
}

#[derive(Debug, Serialize)]
pub struct Lint {
    pub name: &'static str,
    #[serde(flatten)]
    pub status: Status,
}

pub const REGISTRY: &[Lint] = &[
    Lint {
        name: "clippy::iter_next_loop",
        status: Status::Partial {
            gap: "Check that a written next call in the iterable position resolves to the standard Iterator trait. Qualified calls and generated loops are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_skip_zero",
        status: Status::Partial {
            gap: "Resolve skip to Iterator and report the count only when its written expression evaluates to zero. Named values and some constant expressions are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::iterator_step_by_zero",
        status: Status::Partial {
            gap: "Resolve step_by to Iterator and check whether its count evaluates to zero. Some const blocks, macro values and more involved constant expressions are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_nth_zero",
        status: Status::Partial {
            gap: "Check the zero count on Iterator::nth and defer slice-like iter().nth() chains to iter_nth. Associated functions, some constant expressions and generated calls are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_skip_next",
        status: Status::Partial {
            gap: "Check that the adjacent skip and next calls belong to Iterator. A custom skip returning a standard iterator may be treated differently upstream. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_nth",
        status: Status::Partial {
            gap: "Accept standard iteration on slices, Vec and VecDeque, including a receiver adjusted to a slice. Calls involving custom iter methods on slice-adjusting receivers are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::filter_next",
        status: Status::Partial {
            gap: "Resolve the adjacent filter and next or next_back calls to the standard iterator traits. Global or manifest MSRV and atypical custom filter methods are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::while_let_on_iterator",
        status: Status::Partial {
            gap: "Require a stable Iterator::next receiver, a standard Some pattern and a body that does not reuse the iterator. Macro uses are conservatively inferred from tokens, and receivers rooted in statics or complex indices are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::for_unbounded_range",
        status: Status::Partial {
            gap: "Check an open-ended integer or character range when the loop body has no recognized exit. Some generated and indirect divergent paths can be missed. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "dead_code",
        status: Status::Partial {
            gap: "Unreferenced private functions in self-contained ASCII roots and direct nested functions of entry points or exported functions. External modules, general reachability, recursive groups, other items, uncertain macros and fixes remain unchecked",
        },
    },
    Lint {
        name: "dropping_copy_types",
        status: Status::Partial {
            gap: "Calls written in the source; macro arguments and definitions are not checked",
        },
    },
    Lint {
        name: "redundant_semicolons",
        status: Status::Partial {
            gap: "Groups of empty statements in written blocks. Macro expansion and automatic deletion are unchecked",
        },
    },
    Lint {
        name: "unexpected_cfgs",
        status: Status::Partial {
            gap: "Reached cfg and cfg_attr names and Cargo feature values. Other values, cfg! calls, build script declarations, custom flags, generated attributes and fixes remain unchecked",
        },
    },
    Lint {
        name: "unfulfilled_lint_expectations",
        status: Status::Partial {
            gap: "Direct unused_variables on proven single-parameter identity functions, too_many_arguments on known functions and needless_pass_by_value on plain async functions without nested functions or macro calls. Generated items and other targets remain unchecked",
        },
    },
    Lint {
        name: "unreachable_patterns",
        status: Status::Partial {
            gap: "Only identical literal patterns after an unguarded attribute-free arm. No general pattern usefulness analysis",
        },
    },
    Lint {
        name: "unsafe_code",
        status: Status::Partial {
            gap: "Direct functions, traits, impls, extern blocks and unsafe blocks only. Attributes and macro expansion are missing",
        },
    },
    Lint {
        name: "unused_imports",
        status: Status::Partial {
            gap: "Only resolved private data and function imports absent by spelling in a direct file without external modules. Traits, aliases, globs, expansion and cfg-specific uses remain unchecked",
        },
    },
    Lint {
        name: "unused_variables",
        status: Status::Partial {
            gap: "Simple resolved parameters absent by spelling in direct free functions with known attributes and limited standard macros. Local bindings, methods, patterns, shadowing, assignments, expanded uses and fixes remain unchecked",
        },
    },
    Lint {
        name: "while_true",
        status: Status::Partial {
            gap: "Literal true conditions with labels or parentheses. Generated loops, expanded conditions and automatic replacements are unchecked",
        },
    },
    Lint {
        name: "clippy::allow_attributes",
        status: Status::Partial {
            gap: "Explicit outer allow lists with written local MSRV overrides. Cargo and Clippy configuration MSRV, generated attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::allow_attributes_without_reason",
        status: Status::Partial {
            gap: "Explicit allow and expect lists with literal reasons and written local MSRV overrides. Cargo and Clippy configuration MSRV, generated attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::almost_complete_range",
        status: Status::Partial {
            gap: "Written exclusive ASCII character and byte ranges in expressions and patterns. Escaped or constant endpoints, expansion, MSRV settings and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::approx_constant",
        status: Status::Partial {
            gap: "Written f32, f64 and unsuffixed decimal literals near standard constants, including direct local MSRV overrides. Package MSRV, inherited external-module overrides, generated attributes, expanded literals and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::arithmetic_side_effects",
        status: Status::Partial {
            gap: "Fixed-width unsigned From bounds, Wrapping integer division and remainder, f16 and f128 binaries, direct and nested primitive integer binaries, signed boxed negation, borrowed operands, custom operators, core integer add, add_assign and sub_assign methods, saturating_div, wrapping_div, wrapping_rem and wrapping_rem_euclid. Gaps include nested methods, library wrappers, other methods, expansions and configured exemptions",
        },
    },
    Lint {
        name: "clippy::as_conversions",
        status: Status::Partial {
            gap: "Only direct cast expressions. Macro expansion is missing",
        },
    },
    Lint {
        name: "clippy::bad_bit_mask",
        status: Status::Partial {
            gap: "Impossible comparisons with fixed-width unsigned masks and nonnegative signed equality. Pointer widths, signed ordering, nested truncation, expanded code and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::bool_comparison",
        status: Status::Partial {
            gap: "Written equality against boolean literals and strict ordering of proven primitive booleans. Calls, mutable static reads, overloaded operands, macros and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::bool_to_int_with_if",
        status: Status::Partial {
            gap: "Direct opposite zero and one literals in ordinary runtime if expressions. Constant contexts, let conditions, evaluated expressions, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::borrowed_box",
        status: Status::Partial {
            gap: "Direct shared references to a standard Box in signatures, fields and local annotations. Explicit allocators, type aliases, generated types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::box_collection",
        status: Status::Partial {
            gap: "Direct standard Box around standard collections in non-exported declarations. Export reachability through re-exports, explicit allocators, generated types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::box_default",
        status: Status::Partial {
            gap: "Direct standard Box::new with a resolved default, empty Vec constructor or source-written empty vec macro. Return positions, most inferred contexts, other macros, generated expressions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::byte_char_slices",
        status: Status::Partial {
            gap: "Written arrays of byte characters and direct shared borrows. Repeats, arrays containing comments or attributes, generated code and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::cast_enum_truncation",
        status: Status::Partial {
            gap: "Direct fieldless enum variants with resolved discriminants, including fixed-width repr and portable pointer-sized targets. Generated definitions, macro operands and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::cast_lossless",
        status: Status::Partial {
            gap: "Direct fixed-width integer widening, including inferred targets, aliases and macro operands or target types. Same-file declarative macro templates cover integer literals and primitive limits at runtime. Other generated casts, pointer-sized types, floats, suggestions and MSRV configuration are missing",
        },
    },
    Lint {
        name: "clippy::cast_possible_truncation",
        status: Status::Partial {
            gap: "Direct primitive integer narrowing, including pointer-sized integers, and f32/f64 narrowing. Invoked same-file macro templates cover floats, integer literals and primitive MIN and MAX paths. Direct fieldless enum value casts use resolved discriminants. Fixed unsigned parameters and literals reduced by literal right shifts, division, remainder and masks in either mask order are checked for fixed unsigned targets. The Clippy profile estimates reduced widths conservatively, while native mode evaluates literal results. Same-sign narrowing after standard min or clamp checks direct parameters and literals with literal limits at fixed widths through 64 bits. Primitive constant contexts, other reductions, data variants, other generated integer casts, external and procedural macros, generated lint-level scopes, suggestions and MSRV configuration are unchecked",
        },
    },
    Lint {
        name: "clippy::cast_possible_wrap",
        status: Status::Partial {
            gap: "Direct primitive unsigned-to-signed casts of equal width, including 16-, 32- and 64-bit pointer widths. Macro casts, enum sources, custom targets and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::cast_precision_loss",
        status: Status::Partial {
            gap: "Direct primitive integer casts to f32 or f64, with the portable pointer-width bound. Macro casts, enum sources, custom targets and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::cast_sign_loss",
        status: Status::Partial {
            gap: "Direct float-to-unsigned casts, signed literals and bindings, simple constants, unwrap, expect, unwrap_unchecked and unwrap_err_unchecked chains on local Option and Result bindings including single-expression unsafe blocks, core abs methods, primitive signed arithmetic and core integer powers. The Clippy profile also warns on unchecked signed checked_abs and checked_isqrt extraction inside single-expression unsafe blocks. Invoked same-file declarative templates cover floats, signed literals and primitive limits. Custom operators, runtime bitwise expressions, other generated expressions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::char_lit_as_u8",
        status: Status::Partial {
            gap: "Written character literal casts with resolved u8 results. Generated casts, unresolved types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::clone_on_copy",
        status: Status::Partial {
            gap: "Written method and qualified calls to the standard Clone trait, including by-value chains. Generated calls and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::collapsible_else_if",
        status: Status::Partial {
            gap: "Direct else blocks whose sole expression is a nested if, including grouping; symmetric nested decisions, leading comments and inner attributes are excluded. Macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::collapsible_if",
        status: Status::Partial {
            gap: "Source only; macro arguments and definitions are not checked",
        },
    },
    Lint {
        name: "clippy::decimal_bitwise_operands",
        status: Status::Partial {
            gap: "Written decimal integer masks in bitwise and compound assignment operands, including parentheses, blocks, casts, borrows and unary operators. Expanded masks and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::default_numeric_fallback",
        status: Status::Partial {
            gap: "Direct i32 and f64 literals in isolated unused unannotated bindings and independent generic arguments to free functions and methods with ordinary receivers. Includes discarded single-field generic struct and qualified enum constructors, inferred literal results of unused synchronous closures and integer literal matches ending in a wildcard. The Clippy profile also checks unsuffixed i32 and f64 results of direct synchronous closures in unannotated bindings with explicit outputs or later constraints. Flat standard vec lists of unsuffixed integer or float literals are checked in isolated unused untyped bindings. Other inference origins, other patterns, generated literals, other macro inputs, and custom targets remain unchecked",
        },
    },
    Lint {
        name: "clippy::deprecated_cfg_attr",
        status: Status::Partial {
            gap: "Written outer cfg_attr(rustfmt, rustfmt_skip) and rustfmt::skip with supported version scopes. Inner attributes, generated conditions, external module version inheritance and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::deprecated_clippy_cfg_attr",
        status: Status::Partial {
            gap: "Written cargo-clippy feature atoms in cfg and cfg_attr predicates, including disabled inline items. Macro calls, conditional payload predicates, inactive external files and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::deprecated_semver",
        status: Status::Partial {
            gap: "Written deprecated since strings, including raw literals. Escaped strings, generated attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::disallowed_macros",
        status: Status::Partial {
            gap: "Function-like macros including resolved standard re-exports and renamed imports. Local lint levels can differ from Clippy for matches!. Written derive lists are resolved without executing procedural macros. Conditional derives, attribute macros, procedural expansion and unresolved exports are unchecked",
        },
    },
    Lint {
        name: "clippy::disallowed_methods",
        status: Status::Partial {
            gap: "Written calls and paths including inherent primitive and slice methods. Calls in macro arguments and definitions and renames made in another file are missed. Changed mode compares configured paths at package scope only",
        },
    },
    Lint {
        name: "clippy::disallowed_names",
        status: Status::Partial {
            gap: "Default placeholder spellings on written patterns outside direct test scopes. Same-file imports, constants and unit structs can suppress ambiguous names. Glob imports, cross-file resolution, custom configuration, generated patterns and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::disallowed_types",
        status: Status::Partial {
            gap: "Paths and imports in the source. Uses inside macro arguments and definitions and renames made in another file are missed. Changed mode compares configured paths at package scope only",
        },
    },
    Lint {
        name: "clippy::doc_comment_double_space_linebreaks",
        status: Status::Partial {
            gap: "First hard break in simple written paragraphs. Complex Markdown containers, attributes and additional span highlights are unchecked",
        },
    },
    Lint {
        name: "clippy::doc_link_with_quotes",
        status: Status::Partial {
            gap: "Quoted bracket labels in simple written Markdown. Nested, multiline and sophisticated reference links are unchecked",
        },
    },
    Lint {
        name: "clippy::doc_suspicious_footnotes",
        status: Status::Partial {
            gap: "Unresolved numeric labels in simple written documentation. Complex Markdown layouts, raw literal groups, escaped literals and conditional or generated attributes are unchecked",
        },
    },
    Lint {
        name: "clippy::double_comparisons",
        status: Status::Partial {
            gap: "Pairs of written comparisons joining the same simple integer or boolean operands in the same order. Reversed operands, floats, references, overloaded comparisons and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::double_parens",
        status: Status::Partial {
            gap: "Direct repeated grouping, outer grouping around tuples and single-argument grouping. Macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::duplicate_underscore_argument",
        status: Status::Partial {
            gap: "Ordered pairs of simple written parameters in functions, closures and declarations. Conditional parameters, nested patterns, generated signatures and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::duplicated_attributes",
        status: Status::Partial {
            gap: "Repeated active written attribute paths and flat arguments on an owner, including selected cfg_attr payloads. Documentation, derives, nested arguments, attributes split across files, generated items and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::else_if_without_else",
        status: Status::Partial {
            gap: "Direct final else-if branches without a terminating else. Generated chains and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::empty_docs",
        status: Status::Partial {
            gap: "Whitespace-only written documentation and direct string attributes. Expanded documentation and conditional attributes are unchecked",
        },
    },
    Lint {
        name: "clippy::empty_line_after_doc_comments",
        status: Status::Partial {
            gap: "Outer line and block doc comments on written items with blank lines outside comments. Generated comments and edits are unchecked",
        },
    },
    Lint {
        name: "clippy::empty_line_after_outer_attr",
        status: Status::Partial {
            gap: "Written item attributes separated from their item by blank lines outside comments. Conditional attribute expansion and edits are unchecked",
        },
    },
    Lint {
        name: "clippy::empty_loop",
        status: Status::Partial {
            gap: "Direct empty loop expressions including labels and bodies containing only comments or semicolons. Generated loops, configuration-dependent emptiness and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::eq_op",
        status: Status::Partial {
            gap: "Direct primitive operations on matching paths, including grouped paths. Calls, fields, generated expressions, overloaded operators, arbitrary equivalence and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::err_expect",
        status: Status::Partial {
            gap: "Written Result::err().expect() chains when the success type implements Debug, respecting function-level MSRV. Generated and qualified calls, workspace MSRV and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::excessive_precision",
        status: Status::Partial {
            gap: "Written f32 and f64 decimals with surplus significant digits. Configured digit thresholds, expanded literals and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::expect_used",
        status: Status::Partial {
            gap: "Option and Result calls in the source and in macro arguments. Qualified calls inside macros, derive and procedural macros, exact test scopes and target agreement are missing",
        },
    },
    Lint {
        name: "clippy::extra_unused_lifetimes",
        status: Status::Partial {
            gap: "Written function signatures, impl lifetimes and higher-ranked type binders. Trait implementation methods, explicitly ABI-tagged functions, where predicate binders, types from macros and fixes are excluded",
        },
    },
    Lint {
        name: "clippy::float_equality_without_abs",
        status: Status::Partial {
            gap: "Written strict comparisons of floating-point subtraction with a resolved primitive EPSILON constant. Expanded comparisons and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::four_forward_slashes",
        status: Status::Partial {
            gap: "Ordinary four-slash lines before written items. Generated items and unusual comment placement are unchecked",
        },
    },
    Lint {
        name: "clippy::if_not_else",
        status: Status::Partial {
            gap: "Direct inequality and negation in standalone two-way decisions. Generated comparisons, trait resolution and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::ignore_without_reason",
        status: Status::Partial {
            gap: "Bare written ignore annotations in active source. Generated attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::inconsistent_digit_grouping",
        status: Status::Partial {
            gap: "Written decimal integer and fractional groups. Exponent groups, expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::indexing_slicing",
        status: Status::Partial {
            gap: "Direct array, slice and Vec access under default settings, plus source-written local ADTs with applicable inherent get returning Option. External ADTs, strings, macro-generated operations, unresolved bounds and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::ineffective_bit_mask",
        status: Status::Partial {
            gap: "Ordered comparisons with fixed-width unsigned OR and XOR masks and known thresholds. Signed values, pointer widths, expanded code and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::infallible_destructuring_match",
        status: Status::Partial {
            gap: "Simple let initializers returning their sole tuple-constructor binding from a resolved tuple struct or single-variant enum, including rest and reference binding modifiers. Uninhabited alternatives, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::init_numbered_fields",
        status: Status::Partial {
            gap: "Written numbered record initializers without a base, with ordered fields or independently evaluated names and literals. Cross-file type aliases, other reorderable values and expanded code are unchecked",
        },
    },
    Lint {
        name: "clippy::inline_always",
        status: Status::Partial {
            gap: "Written inline(always) on functions and trait methods. Trivial body exclusions use syntax. Expanded bodies, generated attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::inline_fn_without_body",
        status: Status::Partial {
            gap: "Written inline attributes on bodyless trait methods. Generated methods, generated attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::int_plus_one",
        status: Status::Partial {
            gap: "Written non-strict comparisons with a literal unit step on primitive integers. Overloaded operators, grouped steps, constant expressions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::integer_division",
        status: Status::Partial {
            gap: "Direct written division for primitive integers and standard NonZero divisors, including explicitly dereferenced integers. Includes primitive integer divisions written in core debug_assert_eq arguments. Assignments, other macro contexts, generated operators and custom overloads are unchecked",
        },
    },
    Lint {
        name: "clippy::invisible_characters",
        status: Status::Partial {
            gap: "Written string and character expressions with soft hyphen, zero-width space or word joiner, including simple arguments to resolved standard formatting macros. Other macro inputs, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::items_after_statements",
        status: Status::Partial {
            gap: "Written items following an unconditional statement in the same block. Macro-generated statements and items and conditional ordering are unchecked",
        },
    },
    Lint {
        name: "clippy::items_after_test_module",
        status: Status::Partial {
            gap: "Written inline cfg(test) modules in an active test unit followed by ordinary items. Imported tests, multiple test modules, external attribute expansion and conditional ordering are unchecked",
        },
    },
    Lint {
        name: "clippy::just_underscores_and_digits",
        status: Status::Partial {
            gap: "Identifier patterns made only of ASCII underscores and digits in free functions and impl methods. Closure parameters, trait defaults, generated patterns and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::large_digit_groups",
        status: Status::Partial {
            gap: "Written decimal integer and fractional groups. Exponent groups, expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::large_enum_variant",
        status: Status::Partial {
            gap: "Host layouts with known tuple components counted separately when generic parameters prevent a full layout. Unmeasurable generic leaves contribute no known bytes. Enums under a path attribute macro or written by a macro are missed. With --changed, an unchanged enum is rechecked for a held type that a changed file declares, including transitive local path dependents. Name collisions, constants and generated declarations remain gaps",
        },
    },
    Lint {
        name: "clippy::let_and_return",
        status: Status::Partial {
            gap: "Direct untyped local bindings returned immediately from a written block. Direct macro initializers, borrow-sensitive initializers before Rust 2024, destructuring, generated code and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::let_underscore_must_use",
        status: Status::Partial {
            gap: "Statements in the source. Macro arguments and definitions are missed",
        },
    },
    Lint {
        name: "clippy::let_with_type_underscore",
        status: Status::Partial {
            gap: "Written let statements with a top-level underscore type. Generated statements and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::linkedlist",
        status: Status::Partial {
            gap: "Direct standard LinkedList in non-exported declarations. Export reachability through re-exports, explicit allocators, local annotations, generated types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::lossy_float_literal",
        status: Status::Partial {
            gap: "Written non-exponential f32 and f64 literals rounding to a different whole-number spelling. Expanded literals and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_non_exhaustive",
        status: Status::Partial {
            gap: "Written public structs with one nonpublic unit field and public enums with one unused hidden unit variant. Reexports, cross-file visibility and uses, generated declarations, aliases and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_range_patterns",
        status: Status::Partial {
            gap: "Written alternatives of integer literals and bounded literal ranges with a contiguous union. Macros, named constants, open ends and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::many_single_char_names",
        status: Status::Partial {
            gap: "Default threshold in function bodies with written parameters, locals, nested blocks and match arms. Only the first binding span is reported. Custom thresholds, conditional scopes, ambiguous bare constant patterns, standalone constant bodies, generated bindings and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::map_err_ignore",
        status: Status::Partial {
            gap: "Wildcard closures passed directly to Result::map_err using method syntax, including println arguments. Qualified calls, generated callbacks, other macros and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::map_unwrap_or",
        status: Status::Partial {
            gap: "Direct Option and Result map calls followed by unwrap_or or unwrap_or_else, with function-level MSRV and local borrow checks. Generated chains, unwrap_or_default, project-wide MSRV and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::match_bool",
        status: Status::Partial {
            gap: "Two written literal or wildcard arms on a known boolean subject, including guards. Conditional arms, unresolved types, generated matches and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::match_overlapping_arm",
        status: Status::Partial {
            gap: "First crossing of written integer ranges and literals with unguarded arms and simple resolved named integer constants. Other types, attributes on arms, compound constants, generated arms and secondary locations are missing",
        },
    },
    Lint {
        name: "clippy::match_ref_pats",
        status: Status::Partial {
            gap: "Written matches with at least two explicit reference patterns and only wildcard fallback arms. Conditional arms, unresolved subject types, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::match_same_arms",
        status: Status::Partial {
            gap: "Matches written in the source with textually equal bodies that declare no item. Arms are merged only where the patterns between certainly match other values",
        },
    },
    Lint {
        name: "clippy::match_single_binding",
        status: Status::Partial {
            gap: "One unguarded written arm with a wildcard, unit, simple binding, tuple or record pattern. Conditional arms, more complex nested patterns, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::match_wildcard_for_single_variants",
        status: Status::Partial {
            gap: "Final unguarded catch-all for one remaining variant on resolved closed enums, excluding standard Option and Result. Nested exhaustiveness, generated or configured arms and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::mistyped_literal_suffixes",
        status: Status::Partial {
            gap: "Written unsuffixed integer literals with plausible fixed-width suffixes and decimal floats with suspicious exponent endings. Expansions and replacement suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::mixed_attributes_style",
        status: Status::Partial {
            gap: "Matching inner and outer paths on written items, including doc comments and active cfg_attr. Attributes split across module files, generated items and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::mixed_case_hex_literals",
        status: Status::Partial {
            gap: "Written hexadecimal digits, excluding the type suffix. Expanded tokens and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::mod_module_files",
        status: Status::Partial {
            gap: "Conventional external modules resolving to mod.rs outside tests. Explicit path attributes and inline modules are not reported; unavailable generated modules remain read diagnostics",
        },
    },
    Lint {
        name: "clippy::module_inception",
        status: Status::Partial {
            gap: "Written declarations directly inside a same-named inline module. Implicit parents of external files, configured private-module exemptions, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::modulo_one",
        status: Status::Partial {
            gap: "Primitive integer remainder with a literal one, an unsigned constant one or a signed constant negative one. Casts, bitwise complement, unresolved constants, borrowed divisors, overloaded operators, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::multiple_bound_locations",
        status: Status::Partial {
            gap: "Inline type and lifetime bounds repeated on a plain subject in the same function where clause. Additional locations and macro output are excluded",
        },
    },
    Lint {
        name: "clippy::must_use_candidate",
        status: Status::Partial {
            gap: "Public functions and inherent methods reachable from the crate root. Macro output is missed; a parameter that could be changed or a mutable static silences",
        },
    },
    Lint {
        name: "clippy::needless_arbitrary_self_type",
        status: Status::Partial {
            gap: "Written direct Self and single shared or mutable reference receivers. Wrapped or generated receivers and fixes are excluded",
        },
    },
    Lint {
        name: "clippy::needless_bitwise_bool",
        status: Status::Partial {
            gap: "Written boolean bitwise AND and OR with a pure binary or negated right operand. Calls, dereferences, mutable static reads, overloaded operators, macros and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_bool",
        status: Status::Partial {
            gap: "Direct boolean literal branches, paired returns and simple trailing boolean guards. Wrapped constructors, annotated or generated results and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_borrow",
        status: Status::Partial {
            gap: "Written call arguments, reference-typed let initializers, direct match arms in those contexts, shared tuple fields in typed lets, declared tuple parameters and Option::unwrap_or, shared borrows in inferred matches with an independent reference arm (including block tails and single unlabelled loop exits), field and callable-field access, and method receivers with proven built-in reference adjustments. Mutable field reborrows on Copy union members distinguish block copies from direct ManuallyDrop places. Generated expressions, pattern bindings, other union projections, other overloaded deref and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_continue",
        status: Status::Partial {
            gap: "Tail continues and sole-continue if branches within their own written loop. Cross-loop labels, non-tail nested rewrites, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_doctest_main",
        status: Status::Partial {
            gap: "A sole plain main in simple Rust fences. Hidden lines, indented code, complex fences and expanded documentation are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_else",
        status: Status::Partial {
            gap: "Direct empty else blocks without comments. Macro expansion, configuration-dependent emptiness and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_lifetimes",
        status: Status::Partial {
            gap: "Independent named lifetimes on direct input references and nested output references in written signatures, including unrelated where clauses and independent callable bounds in inputs and outputs. Single borrowed dyn trait paths require a resolved trait without lifetime parameters. Supports Box<Self> by value and references to Arc<Self> or Rc<Self> with method-local clippy::msrv of 1.81 or later. Other typed receivers, macros, other opaque return types, explicit lifetime coupling, ambiguous multiple-input outputs and fixes are excluded",
        },
    },
    Lint {
        name: "clippy::needless_maybe_sized",
        status: Status::Partial {
            gap: "Standard Sized requirements and unambiguous attribute-free same-file supertraits for type parameters and argument-position impl Trait. Other imported or qualified supertraits, macro output, associated type bounds and fixes are excluded",
        },
    },
    Lint {
        name: "clippy::needless_parens_on_range_literals",
        status: Status::Partial {
            gap: "Parenthesized written range expression literals, excluding unsuffixed float starts and unary negation. Expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_pass_by_value",
        status: Status::Partial {
            gap: "Parameters of free functions and inherent methods bound by a plain name, including direct shared borrows in single-argument standard dbg! calls. Named and impl Trait inputs check reference implementations for plain inline bounds or one primitive or unit argument with an optional lifetime. Standard Borrow and RangeBounds are exempt. Dependent arguments, separate where bounds and patterns remain incomplete",
        },
    },
    Lint {
        name: "clippy::needless_pub_self",
        status: Status::Partial {
            gap: "Written pub(self) and pub(in self) visibility on free items. Generated visibility and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_question_mark",
        status: Status::Partial {
            gap: "Written return operands and function, closure or async block tails that use core Some or Ok around an identically typed question-mark operand. Implicit branch returns, alias spellings, generated code and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_raw_string_hashes",
        status: Status::Partial {
            gap: "Written raw strings, byte strings and C strings with excess delimiter hashes at default settings, including simple arguments to resolved standard formatting macros. Other macro inputs, expansions, custom hash settings and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_raw_strings",
        status: Status::Partial {
            gap: "Written raw strings, byte strings and C strings without quotes or backslashes in their body, including simple arguments to resolved standard formatting macros. Other macro inputs, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_return",
        status: Status::Partial {
            gap: "Written terminal returns in functions, closures and async blocks, including if branches and match arms. Borrow-sensitive operands, unit transfers in matches with unproven arm types, attributed returns, labeled blocks, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_update",
        status: Status::Partial {
            gap: "Written exhaustive struct updates with all fields resolved, including aliases and shorthand. Generated declarations, conditional fields, changed-only propagation from other files and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::no_mangle_with_rust_abi",
        status: Status::Partial {
            gap: "Written free functions with bodies, implicit Rust ABI and active no_mangle or unsafe(no_mangle) attributes. Generated functions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::non_ascii_literal",
        status: Status::Partial {
            gap: "Written string and character expressions with non-ASCII spelling, including simple arguments to resolved standard formatting macros. Other macro inputs, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::non_minimal_cfg",
        status: Status::Partial {
            gap: "Written singleton all and any, and empty all, reached through all and any in cfg predicates, even on inactive inline items. Negations, cfg_attr and macro predicates, inactive external files and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::nonminimal_bool",
        status: Status::Partial {
            gap: "Written primitive boolean negations, identity operations, selected De Morgan transformations and repeated terms. Methods, calls, overloaded operators, general minimization, generated expressions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::octal_escapes",
        status: Status::Partial {
            gap: "Octal-looking null escapes in written cooked strings and byte strings, including simple formatting substitutions. Other macro inputs, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::ok_expect",
        status: Status::Partial {
            gap: "Written Result::ok().expect() chains when the error type implements Debug. Generated and qualified calls and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::option_env_unwrap",
        status: Status::Partial {
            gap: "Written unwrap and expect calls on a direct, unqualified standard option_env invocation. Generated and qualified calls, aliases, stored values and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::option_option",
        status: Status::Partial {
            gap: "Direct nested Option types in signatures and fields, with same-file renamed imports. Type alias bodies, locals, trait implementations, generated types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::out_of_bounds_indexing",
        status: Status::Partial {
            gap: "Known-length arrays, including references, direct integer constants and range endpoints. Unknown lengths, runtime bounds, slices and Vec, custom Index implementations, generated access and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::overly_complex_bool_expr",
        status: Status::Partial {
            gap: "Written short-circuit expressions with up to five primitive atoms and an irrelevant input. Calls, assignments, generated operands, larger formulas and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::panic",
        status: Status::Partial {
            gap: "Direct panic macros and standard panic_any path calls including same-file import aliases. Test builds distinguish ordinary root code from test functions and inline cfg(test) scopes. External modules retain a broad exemption. Compound cfg, indirect calls, cross-file aliases and generated calls are unchecked",
        },
    },
    Lint {
        name: "clippy::panicking_unwrap",
        status: Status::Partial {
            gap: "Written unwrap, unwrap_err and expect on locals in variant-test branches, including implied conjunctions, disjunctions, negation and standard reference adapters. Other conditions, generated calls, ambiguous mutations and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::partialeq_ne_impl",
        status: Status::Partial {
            gap: "Written ne overrides using the prelude name without visible shadowing or explicit core or std paths. Imported aliases, cross-file shadowing, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::possible_missing_comma",
        status: Status::Partial {
            gap: "Direct array list elements split across lines by subtraction or multiplication at the element indentation or less. Expanded arrays and edits are unchecked",
        },
    },
    Lint {
        name: "clippy::possible_missing_else",
        status: Status::Partial {
            gap: "Adjacent direct if statements and plain or unsafe blocks separated only by same-line whitespace. Expanded expressions and edits are unchecked",
        },
    },
    Lint {
        name: "clippy::precedence",
        status: Status::Partial {
            gap: "Written arithmetic operands of bitwise and shift expressions and method calls on unparenthesized closures with explicit return syntax. Expanded expressions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::precedence_bits",
        status: Status::Partial {
            gap: "Written unparenthesized shift operands of bitwise expressions. Expanded operators and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::print_literal",
        status: Status::Partial {
            gap: "Written string, character and boolean arguments used once in plain placeholders of resolved print macros. Raw formats skip literals that require decoding escapes other than quote and backslash escapes. Parenthesized arguments, generated formats and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::print_stderr",
        status: Status::Partial {
            gap: "Written invocations resolved to standard macros, including aliases. Test exemptions follow compilation mode. Generated invocations are unchecked",
        },
    },
    Lint {
        name: "clippy::print_stdout",
        status: Status::Partial {
            gap: "Written invocations resolved to standard macros, including aliases. Test exemptions follow compilation mode. Generated invocations are unchecked",
        },
    },
    Lint {
        name: "clippy::print_with_newline",
        status: Status::Partial {
            gap: "Written literal formats with a single final line feed and no carriage return in resolved print and eprint macros. Generated formats and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::println_empty_string",
        status: Status::Partial {
            gap: "Written empty string formats passed to resolved println and eprintln macros. Generated formats and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::pub_use",
        status: Status::Partial {
            gap: "Written unrestricted public use statements, including groups, globs and aliases. Generated re-exports and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::pub_with_shorthand",
        status: Status::Partial {
            gap: "Written restricted visibility on free items with a bare self, super or crate scope. Generated visibility and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::pub_without_shorthand",
        status: Status::Partial {
            gap: "Written pub(in ...) visibility on free items with a bare self, super or crate scope. Multi-segment scopes need in. Generated visibility and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::range_minus_one",
        status: Status::Partial {
            gap: "Written inclusive ranges ending in subtraction by a literal one, consumed directly by for loops, selected range methods or builtin indexing. Arbitrary call arguments, expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::range_plus_one",
        status: Status::Partial {
            gap: "Written exclusive ranges ending in addition by a literal one, consumed directly by for loops, selected range methods or builtin indexing. Arbitrary call arguments, expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_at_rest_pattern",
        status: Status::Partial {
            gap: "Written slice patterns containing one binding over a rest. Expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_closure",
        status: Status::Partial {
            gap: "Direct call arguments forwarding unchanged parameters to safe written functions, tuple constructors, immutable safe pointers and noncapturing local closures with lifetime-independent types. Nongeneric free functions also accept independent elided shared inputs with lifetime-independent referents and output. Immediately invoked wrappers around safe functions are checked with matching arity. Borrowed stateful closures and single-argument generic Fn or FnMut callbacks are checked for Option::map and Iterator::for_each. Iterator::reduce accepts borrowed generic binary callbacks with identical unchanged input and output types. Borrowed nullary callbacks are checked for synchronous unit-returning free functions with a single FnMut() or FnOnce() bound. Shared function items with explicit static reference outputs are checked for a sole Fn() bound with matching output. Only the Clippy profile checks mixed generic and elided shared inputs in a direct Fn consumer, concrete Deref chains to nullary function pointers with shared static outputs and LazyCell closures in Iterator::map. No edit is offered for these wrappers. Option::or_else accepts a free function when both written types specify the same shared static reference with a lifetime-independent referent. Empty unqualified standard vec macro bodies are checked in zero-argument wrappers. Stored wrappers, moving stateful callees, receiver forwarding, other macro bodies and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_closure_for_method_calls",
        status: Status::Partial {
            gap: "Written single-parameter call arguments forwarding to safe nullary methods with unchanged by-value, shared or mutable receiver types. Stored closures, non-nullary calls, explicitly typed or lifetime-bound receivers, expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_field_names",
        status: Status::Partial {
            gap: "Written record expressions with bare identifiers, including raw names and function-local MSRV. Invoked same-file macro_rules arms cover literal field and binding names with invocation levels. Substituted names, generated lint scopes, other macro output, inherited MSRV and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_pattern",
        status: Status::Partial {
            gap: "Written identifier bindings followed by a wildcard subpattern. Generated patterns and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_static_lifetimes",
        status: Status::Partial {
            gap: "Written references in free constants and statics through reference, array, slice and tuple types. Callable and generic arguments, associated items, manifest MSRV, and macro output are excluded",
        },
    },
    Lint {
        name: "clippy::ref_option_ref",
        status: Status::Partial {
            gap: "Direct shared references to Option of a shared reference, with same-file renamed imports. Aliases of the reference shape, generated types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::repr_packed_without_abi",
        status: Status::Partial {
            gap: "Written packed or packed(N) on structs and unions without explicit C or Rust. Conditional representations and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::reversed_empty_ranges",
        status: Status::Partial {
            gap: "Written integer ranges with literal or selected proven constant bounds, including builtin slicing and equal exclusive bounds in direct for loops. Other constants, escaped bytes, generated ranges and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::self_named_module_files",
        status: Status::Partial {
            gap: "Conventional external .rs files with child modules in selected Cargo targets, including test targets. Roots, explicit path override files, inline modules, mod.rs, leaves and generated sources are excluded",
        },
    },
    Lint {
        name: "clippy::semicolon_inside_block",
        status: Status::Partial {
            gap: "Plain and unsafe block statements with a written tail and an external semicolon. Attributed statements, other block modifiers, generated code and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::semicolon_outside_block",
        status: Status::Partial {
            gap: "Plain and unsafe block statements ending in a semicolon-terminated expression. Tail-value and attributed blocks, generated code and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::separated_literal_suffix",
        status: Status::Partial {
            gap: "Written integer and float suffixes with a preceding underscore. Expanded tokens and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::should_panic_without_expect",
        status: Status::Partial {
            gap: "Bare written should_panic annotations in active source. Generated attributes, malformed expected values and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::single_component_path_imports",
        status: Status::Partial {
            gap: "Bare private or visibility-restricted imports in root and inline module item lists from edition 2018, including direct leaves of unprefixed groups. Written self-qualified paths in direct module imports and ordinary source expressions and types are checked in the same file. Block imports, deeper grouping, cross-file resolution, generated imports and references, and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::single_element_loop",
        status: Status::Partial {
            gap: "Nonempty written loops over explicitly listed singleton arrays, references to them or direct iterator methods. Complex loop control flow, generated singleton collections and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::string_slice",
        status: Status::Partial {
            gap: "Direct range indexing of str, String and Cow<str>, including explicit borrows. Generated code, custom Index implementations and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::struct_excessive_bools",
        status: Status::Partial {
            gap: "Written named and tuple fields of primitive bool with the default threshold and default representation. Type aliases, conditional fields and configured thresholds are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_assignment_formatting",
        status: Status::Partial {
            gap: "Direct assignments with negation, dereference or logical negation. Expanded assignments and edits are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_else_formatting",
        status: Status::Partial {
            gap: "Written else branches separated by whitespace, including the conventional Allman layout exception. Generated branches and comments within the branch separator are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_unary_op_formatting",
        status: Status::Partial {
            gap: "Adjacent operators in written binary expressions with negation, dereference or logical negation. Expanded expressions and edits are unchecked",
        },
    },
    Lint {
        name: "clippy::too_many_arguments",
        status: Status::Partial {
            gap: "Direct Rust signatures only. Explicit ABIs, expansions and target-specific parameter selection remain partial",
        },
    },
    Lint {
        name: "clippy::trailing_empty_array",
        status: Status::Partial {
            gap: "Written structs with default representation and zero-length final array fields, including resolved integer constants and supported arithmetic. Array aliases, constant calls, expanded attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::type_repetition_in_bounds",
        status: Status::Partial {
            gap: "Textually equal type predicates in a single where clause or paired with inline bounds, with the default bound threshold. Higher-ranked predicates, alternate spellings, configured thresholds and fixes are excluded",
        },
    },
    Lint {
        name: "clippy::unnecessary_literal_unwrap",
        status: Status::Partial {
            gap: "Written Option and Result extraction from standard variants, including simple immutable local initializers. Generated and qualified calls, indirection and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_self_imports",
        status: Status::Partial {
            gap: "Written prefixed groups whose only leaf is self, including nested groups and aliases. Generated imports and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unneeded_field_pattern",
        status: Status::Partial {
            gap: "Written record fields with a direct wildcard, including an existing rest. Parenthesized wildcards, conditional fields, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unneeded_struct_pattern",
        status: Status::Partial {
            gap: "Written empty brace or rest-only patterns on resolved unit enum variants. Unresolved and generated patterns and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unreadable_literal",
        status: Status::Partial {
            gap: "Long written integer and fractional digit sequences in supported bases. Exponent groups, expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::unseparated_literal_suffix",
        status: Status::Partial {
            gap: "Written integer and float suffixes without a preceding underscore. Expanded tokens and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unusual_byte_groupings",
        status: Status::Partial {
            gap: "Written binary, octal and hexadecimal groups with a UUID layout exemption. Expanded tokens and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unwrap_or_default",
        status: Status::Partial {
            gap: "Written Option and Result calls with proven default fallbacks, including selected Vec and String forms. Entry APIs, other constructors, generated and qualified calls, workspace MSRV and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::unwrap_used",
        status: Status::Partial {
            gap: "Option and Result calls in the source and in macro arguments. Qualified calls inside macros, derive and procedural macros, exact test scopes and target agreement are missing",
        },
    },
    Lint {
        name: "clippy::useless_conversion",
        status: Status::Partial {
            gap: "Direct core From and Into conversions, redundant IntoIterator method calls, and identity From and Into items passed to Option, Result, ControlFlow, or Iterator mapping. Direct call arguments also support single-use generic parameters with a sole core IntoIterator bound, including borrowed and copied dereference targets producing the same iterator. Selected free functions with one additional unary trait obligation are checked by substitution. Other bounds, moves through dereference, other mappings, generated calls and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::vec_box",
        status: Status::Partial {
            gap: "Direct Vec of Box with a concrete sized payload smaller than 4096 bytes. Generic layouts, explicit allocators, configured thresholds, export reachability through re-exports, generated types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::wildcard_enum_match_arm",
        status: Status::Partial {
            gap: "Final unguarded catch-alls for several variants or open enums. Excludes standard Option and Result and doc-hidden variants of foreign non-exhaustive enums. Complex subpatterns, configured arms and generated matches remain incomplete",
        },
    },
    Lint {
        name: "clippy::write_with_newline",
        status: Status::Partial {
            gap: "Written literal formats with a single final line feed and no carriage return in resolved write macros. Generated formats and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::writeln_empty_string",
        status: Status::Partial {
            gap: "Written empty string formats passed to resolved writeln macros. Generated formats and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::zero_divided_by_zero",
        status: Status::Partial {
            gap: "Written f32 and f64 zero literal divisions, including parentheses. Inferred rounding of nonzero spellings, compound constants, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::zero_prefixed_literal",
        status: Status::Partial {
            gap: "Written nonzero decimal integers with leading zeroes. Expanded tokens and suggestions are unchecked",
        },
    },
];

#[cfg(test)]
#[path = "tests/registry.rs"]
mod tests;
