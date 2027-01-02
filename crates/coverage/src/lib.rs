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
        name: "array_into_iter",
        status: Status::Partial {
            gap: "Direct written owned array into_iter methods that resolve to core IntoIterator and are implicitly borrowed in Rust 2015 or 2018. Borrowed receivers, UFCS, inherent methods, complex dereferences, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "async_fn_in_trait",
        status: Status::Partial {
            gap: "Written async methods, required or provided, in explicitly public traits at crate root or nested through explicitly public inline modules. Restricted visibility and private modules are excluded. Re-exports, external modules, generated items, cfg-dependent reachability and nightly return-type notation remain unchecked",
        },
    },
    Lint {
        name: "boxed_slice_into_iter",
        status: Status::Partial {
            gap: "Direct written owned Box<[T]> into_iter methods that resolve to core IntoIterator and are implicitly borrowed in Rust 2015, 2018 or 2021. Borrowed receivers, UFCS, inherent methods, complex dereferences, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "c_void_returns",
        status: Status::Partial {
            gap: "Written free functions, foreign declarations and bare function pointer return types that name standard c_void directly or via a renamed import. Associated items, aliases, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "dead_code",
        status: Status::Partial {
            gap: "Unreferenced private functions in self-contained ASCII roots, direct nested functions of entry points or exported functions, and written non-generic tuple structs with resolved cfg-disabled references and no active external uses. Private same-file inherent methods and selected builtin derives are supported. Method call names alone do not count as free function references. General reachability, recursive groups, other items, uncertain macros and fixes remain unchecked",
        },
    },
    Lint {
        name: "deprecated_where_clause_location",
        status: Status::Partial {
            gap: "Leading where clauses before equals in written associated type definitions in trait impls. Macro expansion, unstable defaults and compiler fixes are unchecked",
        },
    },
    Lint {
        name: "double_negations",
        status: Status::Partial {
            gap: "Directly written adjacent unary minus expressions, reporting only the innermost pair in a chain. Macro expansions, pairs crossing macro boundaries and compiler fixes are unchecked",
        },
    },
    Lint {
        name: "dropping_copy_types",
        status: Status::Partial {
            gap: "Direct standard mem::drop of resolved Copy values in written one-argument calls. Reference arguments, ptr::drop_in_place, macro expansion and unknown Copy answers are not checked. Match-arm exemption uses a conservative syntax side-effect heuristic",
        },
    },
    Lint {
        name: "dropping_references",
        status: Status::Partial {
            gap: "Direct standard mem::drop and ptr::drop_in_place calls with resolved reference arguments. Macro expansion and unavailable raw-pointer target types are not checked. Match-arm exemption uses a conservative syntax side-effect heuristic",
        },
    },
    Lint {
        name: "for_loops_over_fallibles",
        status: Status::Partial {
            gap: "Direct for-loop iterable expressions with resolved standard Option or Result types, including one reference layer. Generic IntoIterator forwarding, aliases unresolved by the worker, expanded loops and fixes remain unchecked",
        },
    },
    Lint {
        name: "forgetting_copy_types",
        status: Status::Partial {
            gap: "Direct standard mem::forget calls with a resolved non-reference Copy argument. Macro expansion and unknown generic Copy answers are not checked",
        },
    },
    Lint {
        name: "forgetting_references",
        status: Status::Partial {
            gap: "Direct standard mem::forget calls with a resolved reference argument. Macro expansion is not checked",
        },
    },
    Lint {
        name: "function_casts_as_integer",
        status: Status::Partial {
            gap: "Written free and associated function items and local function item bindings cast to primitive integer types. Type aliases, inferred targets, expanded casts and fixes are unchecked",
        },
    },
    Lint {
        name: "function_item_references",
        status: Status::Partial {
            gap: "Direct and locally bound references to free or associated function items used with pointer formatting in resolved standard print, println and format macros. Function pointers, pointer references, nonfunction references, shadowed macros, other formatting macros, transmute, raw casts, Pointer bounds, external expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "invalid_nan_comparisons",
        status: Status::Partial {
            gap: "Written comparisons with resolved primitive f32::NAN or f64::NAN on either side, including direct references and parenthesized operands. Deprecated module constants, user constants, local bindings, block-wrapped or computed operands, f16 and f128, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "irrefutable_let_patterns",
        status: Status::Partial {
            gap: "Direct if-let and while-let patterns when worker evidence proves a simple irrefutable binding. Let-else, guards, nested patterns, expansions and fixes remain unchecked",
        },
    },
    Lint {
        name: "missing_abi",
        status: Status::Partial {
            gap: "Written extern functions, function pointer types and extern blocks without an ABI string in Rust 2021 and 2024. Macro-expanded declarations, editions before 2021 and ABI suggestions remain unchecked",
        },
    },
    Lint {
        name: "non_camel_case_types",
        status: Status::Partial {
            gap: "Written structs, enums, unions, aliases, traits, associated types, variants and type parameters. Trait aliases, full Unicode case mapping and macro-generated names remain unchecked",
        },
    },
    Lint {
        name: "non_shorthand_field_patterns",
        status: Status::Partial {
            gap: "Written record pattern fields whose binding spelling exactly matches the field spelling. Type-resolved field identity, tuple patterns, generated patterns and macro expansion remain unchecked",
        },
    },
    Lint {
        name: "non_snake_case",
        status: Status::Partial {
            gap: "Written function, method, module, field, lifetime parameter and resolved identifier binding names. Foreign ABI exceptions, executable crate exemption, fn pointer names, macro expansion and compiler name-resolution details remain unchecked",
        },
    },
    Lint {
        name: "non_upper_case_globals",
        status: Status::Partial {
            gap: "Written constants, associated constants, statics and const parameters. Constant paths in patterns, no_mangle attributes, effective visibility, Unicode mappings and macro expansion remain unchecked",
        },
    },
    Lint {
        name: "path_statements",
        status: Status::Partial {
            gap: "Written bare path expressions terminated by semicolons. Type-dependent drop diagnostics use the same site, but drop-sensitive messaging, macro expansion and other path forms remain unchecked",
        },
    },
    Lint {
        name: "redundant_semicolons",
        status: Status::Partial {
            gap: "Groups of empty statements in written blocks. Macro expansion and automatic deletion are unchecked",
        },
    },
    Lint {
        name: "special_module_name",
        status: Status::Partial {
            gap: "Active written out-of-line mod lib and mod main declarations at crate roots, excluding direct path overrides. Nested declarations, external module files, cfg-disabled declarations, macro-generated declarations and fixes remain unchecked",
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
            gap: "Direct indexing_slicing on simple slice first and get accessors, unused_variables on proven single-parameter identity functions, too_many_arguments on known functions and needless_pass_by_value on plain async functions without nested functions or macro calls. Generated items and other targets remain unchecked",
        },
    },
    Lint {
        name: "unreachable_code",
        status: Status::Partial {
            gap: "The first following statement in a directly terminated written block after return, break, continue or a direct diverging macro. Conditional exits, async or await desugaring, generated control flow and fixes remain unchecked",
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
        name: "unused_allocation",
        status: Status::Partial {
            gap: "Direct standard Box::new calls whose resolved expression is implicitly borrowed outside Box. Other allocation constructors, macro expansion and unavailable adjustments are not checked",
        },
    },
    Lint {
        name: "unused_braces",
        status: Status::Partial {
            gap: "Single-line plain blocks around direct if and while conditions. Other expression contexts, temporary lifetime changes, multiline blocks, attributes and macro expansion remain unchecked",
        },
    },
    Lint {
        name: "unused_comparisons",
        status: Status::Partial {
            gap: "Written comparisons of a known primitive unsigned integer with literal zero for the always-true or always-false minimum boundary. Signed extrema, other widths and limits, general constants, overloaded operators, expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "unused_doc_comments",
        status: Status::Partial {
            gap: "Outer doc comments directly preceding a let statement. Doc attributes, comments on other statement and expression forms, macro expansion and compiler attachment details remain unchecked",
        },
    },
    Lint {
        name: "unused_imports",
        status: Status::Partial {
            gap: "Only resolved private data and function imports absent by spelling in a direct file without external modules. Traits, aliases, globs, expansion and cfg-specific uses remain unchecked",
        },
    },
    Lint {
        name: "unused_labels",
        status: Status::Partial {
            gap: "Written loop labels and matching direct break or continue targets within the loop body. Shadowing, macro expansion and other label resolution contexts remain unchecked",
        },
    },
    Lint {
        name: "unused_must_use",
        status: Status::Partial {
            gap: "Direct expression statements with a resolved #[must_use] result type or function. Operators, some opaque and trait-provided must-use facts, macros, block-tail expressions and unavailable types are not checked",
        },
    },
    Lint {
        name: "unused_mut",
        status: Status::Partial {
            gap: "Simple directly written local bindings with no visible assignment, mutable borrow or method use in their enclosing block. Shadowing, nested binding resolution, closure captures, macro expansion and indirect mutation remain unchecked",
        },
    },
    Lint {
        name: "unused_parens",
        status: Status::Partial {
            gap: "Direct parentheses around if and while conditions, match scrutinees and return values. Pattern, call argument, assignment, macro expansion and other grammar-sensitive contexts remain unchecked",
        },
    },
    Lint {
        name: "unused_variables",
        status: Status::Partial {
            gap: "Simple resolved parameters absent by spelling in direct free functions with known attributes and limited standard macros. Direct immutable locals initialized by integer literals or unqualified calls to same-module functions written to return u8 include underscore fixes for resolved bindings. Methods, complex patterns, shadowing, assignments, expanded uses and parameter fixes remain unchecked",
        },
    },
    Lint {
        name: "while_true",
        status: Status::Partial {
            gap: "Literal true conditions with labels or parentheses. Generated loops, expanded conditions and automatic replacements are unchecked",
        },
    },
    Lint {
        name: "clippy::absurd_extreme_comparisons",
        status: Status::Partial {
            gap: "Written primitive integer and Boolean ordering with known extrema, including associated constants. Legacy minimum and maximum function calls are excluded. General constant expressions, unconventional constant names, target-dependent widths, casts, macros and fixes are incomplete",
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
        name: "clippy::almost_swapped",
        status: Status::Partial {
            gap: "Adjacent written assignments and simple local declarations with matching stable places. General index equivalence and generated code are unchecked",
        },
    },
    Lint {
        name: "clippy::approx_constant",
        status: Status::Partial {
            gap: "Written f32, f64 and unsuffixed decimal literals near standard constants, including direct local MSRV overrides. Package MSRV, inherited external-module overrides, generated attributes, expanded literals and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::arc_with_non_send_sync",
        status: Status::Partial {
            gap: "Direct standard Arc::new with resolved concrete RefCell, MutexGuard or RwLock guard arguments and explicit raw pointer casts. General auto trait resolution, generic substitutions and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::arithmetic_side_effects",
        status: Status::Partial {
            gap: "Fixed-width unsigned From bounds, Wrapping integer division and remainder, f16 and f128 binaries, direct and nested primitive integer binaries, signed boxed negation, borrowed operands, custom operators, core integer add, add_assign and sub_assign methods, saturating_div, wrapping_div, wrapping_rem and wrapping_rem_euclid. Also checks selected same-file macro operations and honors configured integer exemptions. Gaps include nested methods, library wrappers, other methods, external macros and other exemption types",
        },
    },
    Lint {
        name: "clippy::assertions_on_result_states",
        status: Status::Partial {
            gap: "Selected written assertions on Result values. Complex moves, custom messages and generated assertions remain outside this comparison",
        },
    },
    Lint {
        name: "clippy::cloned_instead_of_copied",
        status: Status::Partial {
            gap: "Standard Option and Iterator receivers with Copy referents and separate MSRV thresholds. Generated calls and additional adjustments remain unchecked",
        },
    },
    Lint {
        name: "clippy::comparison_chain",
        status: Status::Partial {
            gap: "Selected ordered comparison chains with repeated operands. General expression equivalence and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::create_dir",
        status: Status::Partial {
            gap: "Written standard create_dir calls with direct or module imports. Renamed functions, indirect calls and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::decimal_literal_representation",
        status: Status::Partial {
            gap: "Decimal integer expressions at the default threshold. Custom threshold settings and generated literals remain unchecked",
        },
    },
    Lint {
        name: "clippy::default_union_representation",
        status: Status::Partial {
            gap: "Selected written scalar and array fields. Unknown layouts and generated unions remain incomplete",
        },
    },
    Lint {
        name: "clippy::deref_by_slicing",
        status: Status::Partial {
            gap: "Written full-range borrows of vectors, strings and slices. Custom dereference targets and macro expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::derive_partial_eq_without_eq",
        status: Status::Partial {
            gap: "Public written derives with simple Eq-capable fields or bare type parameters. Associated projections, custom derives and general trait solving remain incomplete",
        },
    },
    Lint {
        name: "clippy::empty_drop",
        status: Status::Partial {
            gap: "Written standard destructors with empty bodies or nested empty tail blocks. Generated implementations remain incomplete",
        },
    },
    Lint {
        name: "clippy::error_impl_error",
        status: Status::Partial {
            gap: "Selected visible Error declarations and aliases. Generated items and complex visibility remain incomplete",
        },
    },
    Lint {
        name: "clippy::exhaustive_enums",
        status: Status::Partial {
            gap: "Written exported enums. Conditional attributes and generated declarations remain incomplete",
        },
    },
    Lint {
        name: "clippy::exhaustive_structs",
        status: Status::Partial {
            gap: "Written exported structs with public fields. Generated and conditional fields remain incomplete",
        },
    },
    Lint {
        name: "clippy::explicit_deref_methods",
        status: Status::Partial {
            gap: "Selected written dereference calls and macro arguments. Complex dereference chains and generated calls remain incomplete",
        },
    },
    Lint {
        name: "clippy::filetype_is_file",
        status: Status::Partial {
            gap: "Written calls on standard FileType values. Expansions and help notes remain incomplete",
        },
    },
    Lint {
        name: "clippy::filter_map_next",
        status: Status::Partial {
            gap: "Written standard Iterator chains with MSRV checks. Generated calls and fix confidence remain incomplete",
        },
    },
    Lint {
        name: "clippy::float_arithmetic",
        status: Status::Partial {
            gap: "Written runtime primitive f16, f32, f64 and f128 addition, subtraction, multiplication, division, remainder, compound assignment and supported unary negation, including float references and outermost reports. Constant and static initializers, folded unary constants, uncertain types, custom operators and generated macro syntax are unchecked",
        },
    },
    Lint {
        name: "clippy::as_conversions",
        status: Status::Partial {
            gap: "Only direct cast expressions. Macro expansion is missing",
        },
    },
    Lint {
        name: "clippy::as_pointer_underscore",
        status: Status::Partial {
            gap: "Written raw pointer casts with an immediately inferred pointee type. Inferred types nested in another target shape, generated casts, and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::as_ptr_cast_mut",
        status: Status::Partial {
            gap: "Direct written casts of resolved standard String, Vec and slice as_ptr calls returning const pointers to mutable raw pointers, including inferred pointees. Custom methods, mutable-pointer returns, const targets, generated calls, block-wrapped calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::as_underscore",
        status: Status::Partial {
            gap: "Written casts whose entire target is inferred. Inferred types nested in another target shape, generated casts, and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::assert_is_empty",
        status: Status::Partial {
            gap: "Direct standard assert and debug_assert predicates without a message on strings, slices, arrays and vectors with printable and comparable elements. Generated predicates, macro aliases and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::assertions_on_constants",
        status: Status::Partial {
            gap: "Written standard assert macros on boolean literals, named boolean constants and simple literal operations. Configuration expressions, general const evaluation, generated assertions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::impl_trait_in_params",
        status: Status::Partial {
            gap: "Direct anonymous parameters in public free functions and inherent methods. Nested generic bindings and configurable trait API policy remain incomplete",
        },
    },
    Lint {
        name: "clippy::inefficient_to_string",
        status: Status::Partial {
            gap: "Written shared references to str, String and Cow of str before Rust 1.82. Generated and mutable receivers remain incomplete",
        },
    },
    Lint {
        name: "clippy::same_name_method",
        status: Status::Partial {
            gap: "Written inherent methods sharing names with implemented trait methods including defaults and derived Clone. Other generated methods, unresolved types and secondary notes remain unchecked",
        },
    },
    Lint {
        name: "clippy::iter_on_single_items",
        status: Status::Partial {
            gap: "Written singleton arrays and standard Some calls in unconstrained expressions and next chains, including assertion operands. General argument unification and generated expressions remain unchecked",
        },
    },
    Lint {
        name: "clippy::iter_on_empty_collections",
        status: Status::Partial {
            gap: "Selected empty array and Option iterator calls including written assertion arguments. General type unification and generated calls remain incomplete",
        },
    },
    Lint {
        name: "clippy::iter_with_drain",
        status: Status::Partial {
            gap: "Full ranges on owned Vec and VecDeque locals. General constant evaluation and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::let_underscore_untyped",
        status: Status::Partial {
            gap: "Selected written initializers with semantic evidence. Generated lets and type suggestability remain incomplete",
        },
    },
    Lint {
        name: "clippy::manual_assert_eq",
        status: Status::Partial {
            gap: "Written standard assert and debug_assert equality or inequality conditions with worker-proven Debug and Sized operands, including primitives and direct same-package function calls. Two-part machine-applicable edits replace the macro suffix and comparison separator. Explicit messages, const contexts, raw pointers, byte-slice-like operands, non-Debug types and inequalities with constant operands are excluded. Nested or parenthesized comparisons, indirect calls, const-function evaluation and generated assertions remain unchecked",
        },
    },
    Lint {
        name: "clippy::assigning_clones",
        status: Status::Partial {
            gap: "Direct Clone::clone assignments with resolved concrete Clone implementations that explicitly define clone_from, separate parameter sources, and initialized simple destinations including direct mutable-reference dereferences. Offers clone_from for a mutable Box or owned DerefMut wrapper parameter and a distinct owned source parameter matching the dereferenced payload. Supports clone_from and clone_into for standard format output assigned to initialized String locals and parameters. Also checks standard str parameter assignments to String parameters through up to two dereferences with clone_into suggestions. Rebound source aliases, borrow dependencies, generic or unresolved implementations, derived and default clone_from, same-impl recursion, other ToOwned calls, projections, other boxes, operators, other macros, test functions and other Clone fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::assign_op_pattern",
        status: Status::Partial {
            gap: "Written primitive operands and selected standard String, Cow and Wrapping Add assignments when typed resolution proves both Add and matching AddAssign. Direct local targets must occur exactly once. Integer vector addition supports distinct literal indices on one local with a compound edit. Generic bounds, other projections, const stability, expansions and other fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::async_yields_async",
        status: Status::Partial {
            gap: "Direct async block tails whose expression is proven to implement the standard Future trait. Control-flow returns, async functions, closure bodies and expansions are unchecked",
        },
    },
    Lint {
        name: "clippy::await_holding_invalid_type",
        status: Status::Partial {
            gap: "A directly bound configured ADT type in an async function is checked only when a named post-await use proves liveness. Destructor-only liveness, coroutine layout, multi-await paths and macros remain unchecked",
        },
    },
    Lint {
        name: "clippy::await_holding_lock",
        status: Status::Partial {
            gap: "A directly initialized local whose standard MutexGuard or RwLock guard type is proven and whose containing statement list has a later written await. Coroutine liveness, aliases, explicit drop behavior, nested scopes, parking_lot and complex control flow remain unchecked",
        },
    },
    Lint {
        name: "clippy::await_holding_refcell_ref",
        status: Status::Partial {
            gap: "A directly initialized local whose standard Ref or RefMut type is proven and whose containing statement list has a later written await. Coroutine liveness, aliases, explicit drop behavior, nested scopes and complex control flow remain unchecked",
        },
    },
    Lint {
        name: "clippy::bad_bit_mask",
        status: Status::Partial {
            gap: "Impossible comparisons with fixed-width unsigned masks and nonnegative signed equality. Shifts use the fixed width of the left operand. Pointer widths, signed ordering, values beyond i128, expanded code and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::big_endian_bytes",
        status: Status::Partial {
            gap: "Written primitive byte conversions including f16 and f128. Macro-origin identifiers remain incomplete",
        },
    },
    Lint {
        name: "clippy::host_endian_bytes",
        status: Status::Partial {
            gap: "Written primitive byte conversions including f16 and f128. Macro-origin identifiers remain incomplete",
        },
    },
    Lint {
        name: "clippy::little_endian_bytes",
        status: Status::Partial {
            gap: "Written primitive byte conversions including f16 and f128. Macro-origin identifiers remain incomplete",
        },
    },
    Lint {
        name: "clippy::bind_instead_of_map",
        status: Status::Partial {
            gap: "Standard Option and Result bindings with direct constructors and simple closure branches that all construct the same variant. Explicit returns, propagation, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::blanket_clippy_restriction_lints",
        status: Status::Partial {
            gap: "Written warn, deny and forbid attributes containing the direct clippy::restriction group. Command-line settings and attributes with unusual nested syntax are unchecked",
        },
    },
    Lint {
        name: "clippy::block_scrutinee",
        status: Status::Partial {
            gap: "Empty ordinary blocks around direct match and if-let or while-let scrutinees in pre-2024 editions. Temporary lifetime distinctions and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::blocks_in_conditions",
        status: Status::Partial {
            gap: "Ordinary block expressions directly used as if, while or match conditions, including simple match scrutinees. Closures with blocks, temporary drop analysis, returns and expansion context remain unchecked",
        },
    },
    Lint {
        name: "clippy::bool_assert_comparison",
        status: Status::Partial {
            gap: "Written standard equality and inequality assertions with one literal boolean and a copyable operand whose Not output is bool. Generated assertions, aliased macros and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::bool_comparison",
        status: Status::Partial {
            gap: "Written equality against Boolean literals and strict ordering of proven primitive booleans, including visible same-file macros expanding to a direct Boolean call. Other macro shapes, mutable static reads, overloaded operands and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::bool_to_int_with_if",
        status: Status::Partial {
            gap: "Direct opposite zero and one literals in ordinary runtime if expressions. Constant contexts, let conditions, evaluated expressions, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::borrow_as_ptr",
        status: Status::Partial {
            gap: "Explicit common-pointee casts and typed raw-pointer adjustments of written place borrows. Respects effective MSRV; temporary borrows, trait-object casts, macro output and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::borrow_deref_ref",
        status: Status::Partial {
            gap: "Written shared reborrows of shared references. Dereferencing parents, mutable places and some closure captures are skipped",
        },
    },
    Lint {
        name: "clippy::borrow_interior_mutable_const",
        status: Status::Partial {
            gap: "Resolved borrows of named constants with proven interior mutability, including selected product projections, implicit receiver borrows, active imported enum payloads and selected trait constant defaults. Arbitrary const evaluation, unresolved trait values, expansions and fixes remain unchecked",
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
        name: "clippy::boxed_local",
        status: Status::Partial {
            gap: "Direct written function parameters spelled Box with small primitive payloads, used only through a direct dereference or unused. Layout thresholds, trait objects, trait methods, closures, nested and indirect escapes, moves and full ownership analysis are not checked",
        },
    },
    Lint {
        name: "clippy::branches_sharing_code",
        status: Status::Partial {
            gap: "Written if chains with shared starts or ends and tail-position matches with equal block tails. Checks selected bindings, types and ordered drop. General expansions, some equivalent forms and multipart suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::builtin_type_shadow",
        status: Status::Partial {
            gap: "Direct generic type parameters matching primitive spellings. Const parameters, raw identifiers, resolved aliases and generated declarations are unchecked",
        },
    },
    Lint {
        name: "clippy::by_ref_peekable_peek",
        status: Status::Partial {
            gap: "Direct standard Iterator by_ref, peekable and peek chains. Macro-origin exclusions, cloneability suggestions and subsequent iterator-use analysis are unchecked",
        },
    },
    Lint {
        name: "clippy::byte_char_slices",
        status: Status::Partial {
            gap: "Written arrays of byte characters and direct shared borrows. Repeats, arrays containing comments or attributes, generated code and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::bytes_count_to_len",
        status: Status::Partial {
            gap: "Written str and String bytes().count() chains with standard method evidence. Other byte iterators, aliases, macro expansions and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::bytes_nth",
        status: Status::Partial {
            gap: "Written str and String bytes().nth() chains with standard iterator evidence. Unwrap-specific suggestions, indirect chains, aliases and macro expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::cast_abs_to_unsigned",
        status: Status::Partial {
            gap: "Direct runtime abs casts and standard assert_eq operands respect Rust 1.51. Constant contexts, generated expressions and other macro arguments remain unchecked",
        },
    },
    Lint {
        name: "clippy::cast_enum_constructor",
        status: Status::Partial {
            gap: "Direct local tuple enum constructors cast to written integer types. External and re-exported constructors, aliases, expansions and semantic path resolution are unchecked",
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
            gap: "Runtime fixed-width integer widening, lossless conversions into f32 or f64, and Boolean-to-integer casts at Rust 1.28 or later, including resolved aliases. Same-file declarative macro templates cover integer literals and primitive limits. Other generated casts, other float widths, pointer-sized integer sources and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::cast_nan_to_int",
        status: Status::Partial {
            gap: "Direct f32::NAN and f64::NAN casts to written primitive integer types. Other constant expressions, aliases and generated casts are unchecked",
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
            gap: "Direct float-to-unsigned casts, signed literals and bindings, simple constants, unwrap, expect, unwrap_unchecked and unwrap_err_unchecked chains on local Option and Result bindings including single-expression unsafe blocks, core abs methods, primitive signed arithmetic and core integer powers. Signed wrapping powers can overflow even with an even exponent. Native mode exempts exponent zero. Native mode exempts checked powers with even exponents after unwrap. Both modes exempt even exponents or a known nonnegative base after expect. The Clippy profile also warns on unchecked signed checked_abs and checked_isqrt extraction inside single-expression unsafe blocks. Invoked same-file declarative templates cover floats, signed literals and primitive limits. Custom operators, runtime bitwise expressions, other generated expressions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::cast_slice_different_sizes",
        status: Status::Partial {
            gap: "Direct written raw slice casts between different nonzero, layout-resolved element sizes, including nested tail block locations. Other cast chains, unavailable layouts, expansions and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::cast_slice_from_raw_parts",
        status: Status::Partial {
            gap: "Resolved slice constructors in written casts and direct coercions. Renamed functions, package MSRV, macros and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::cfg_not_test",
        status: Status::Partial {
            gap: "Written cfg attributes with odd negation depth around test are checked on active scopes. cfg_attr, inner attributes, generated predicates, custom cfg evaluation and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::char_indices_as_byte_indices",
        status: Status::Partial {
            gap: "Direct indexes from chars().enumerate() into the same written str or String in a for-loop. Tuple field access, byte-index methods, aliases, changed receivers, other loop shapes and macros remain unchecked",
        },
    },
    Lint {
        name: "clippy::char_lit_as_u8",
        status: Status::Partial {
            gap: "Written character literal casts with resolved u8 results. Generated casts, unresolved types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::chars_last_cmp",
        status: Status::Partial {
            gap: "Written standard str chars().last() comparisons to Some(character), including inequality. next_back, nonliteral character expressions, other Option forms and macro expansion are unchecked",
        },
    },
    Lint {
        name: "clippy::chars_next_cmp",
        status: Status::Partial {
            gap: "Written standard str chars().next() comparisons to Some(character), including inequality. Nonliteral character expressions, other Option forms and macro expansion are unchecked",
        },
    },
    Lint {
        name: "clippy::checked_conversions",
        status: Status::Partial {
            gap: "Direct unsigned maximum checks and two-sided signed checks with widened primitive limits. General expressions, macro expansion and configured MSRV remain incomplete",
        },
    },
    Lint {
        name: "clippy::chunks_exact_to_as_chunks",
        status: Status::Partial {
            gap: "Direct chunks_exact() or chunks_exact_mut() calls whose resolved method belongs to a non-ADT slice and whose chunk size is a positive direct constant, plus standalone const parameters, concrete size_of calls, simple const and unsafe blocks, and local const identity functions with literal const arguments. If or match contexts are skipped to avoid unified result types; generic const expressions, package MSRV and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::clear_with_drain",
        status: Status::Partial {
            gap: "Direct discarded calls to resolved standard Vec, VecDeque and String drains over a full range, plus no-argument BinaryHeap, HashMap and HashSet drains. Aliases, arbitrary constants, macro expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::clone_on_copy",
        status: Status::Partial {
            gap: "Written method and qualified calls to the standard Clone trait, including by-value chains. Generated calls and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::clone_on_ref_ptr",
        status: Status::Partial {
            gap: "Written zero-argument Clone methods on standard Rc, Arc and Weak types after peeling references. Alias imports, unsized payloads, trait-object coercions, cyclic Weak receivers, parenthesized borrows and typed declarative macro receivers are checked. Expanded method calls, procedural macro execution and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::cloned_ref_to_slice_refs",
        status: Status::Partial {
            gap: "Shared singleton array borrows from resolved clone-like calls on stable receivers. Complex receiver expressions, inherited MSRV and generated code are unchecked",
        },
    },
    Lint {
        name: "clippy::cmp_null",
        status: Status::Partial {
            gap: "Written equality with one resolved standard null constructor. Expanded comparisons and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::cmp_owned",
        status: Status::Partial {
            gap: "Standard ToOwned and ToString comparisons plus selected String and PathBuf From calls and borrowed char edits. Generic obligations, expansions and other fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::cognitive_complexity",
        status: Status::Partial {
            gap: "Counts written branches, match guards and returns with direct scoped limits. Expansion, some desugarings and inferred return adjustments are unchecked",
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
            gap: "Written nested if statements, with machine-applicable edits for plain multiline conditions. Macro expansions and edits for let chains and ambiguous source layout remain unchecked",
        },
    },
    Lint {
        name: "clippy::collapsible_match",
        status: Status::Partial {
            gap: "Nested matches and if-let with wildcard or Option None fallbacks, reference operators, independent guards and versioned or-patterns. Guard edits cover direct comparisons and boolean conditions before a final wildcard with matching literal or unit fallback. Complex conditions, reference transformations and nested pattern fixes remain partial",
        },
    },
    Lint {
        name: "clippy::collapsible_str_replace",
        status: Status::Partial {
            gap: "Adjacent standard str replace calls with distinct written character literals and identical written replacement expressions. Longer chain semantics, nonliteral inputs, expansion and automatic edits are unchecked",
        },
    },
    Lint {
        name: "clippy::collection_is_never_read",
        status: Status::Partial {
            gap: "Simple mutable standard collection bindings used only for direct discarded insert, push, push_front or clear calls, including Option insert, plus Vec reassignment, reverse, unit-typed clear and discarded is_empty on immutable integer vector literals. Other methods, projected writes, captures and nested uses remain unchecked",
        },
    },
    Lint {
        name: "clippy::comparison_to_empty",
        status: Status::Partial {
            gap: "Written equality, inequality and let conditions comparing standard strings or sequences with empty literals. Includes direct empty string comparisons in standard println arguments. Custom comparisons, generated expressions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::confusing_method_to_numeric_cast",
        status: Status::Partial {
            gap: "Primitive min/max method paths cast directly to written integer types. Resolved method identity, aliases and non-path expressions are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_without_into_iter",
        status: Status::Partial {
            gap: "Written inherent iterator methods on exported types with a resolved Iterator return and no corresponding borrowed IntoIterator implementation. Generated methods, unresolved projections and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::into_iter_without_iter",
        status: Status::Partial {
            gap: "Written borrowed standard IntoIterator implementations on exported types without the corresponding inherent iterator method. Generated implementations, unresolved deref chains and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::copy_iterator",
        status: Status::Partial {
            gap: "Written direct Iterator implementations on concrete local types with worker-proven Copy, including renamed standard Iterator imports and derived or explicit Copy implementations. Generic self types, generated implementations, unresolved traits or types, and diagnostic notes are unchecked",
        },
    },
    Lint {
        name: "clippy::const_is_empty",
        status: Status::Partial {
            gap: "Direct string and byte string literals plus immutable local chains initialized from them, with standard is_empty evidence and active use-site cfg. Cfg-dependent initializers, named constants, arrays, const blocks, macro expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::crate_in_macro_def",
        status: Status::Partial {
            gap: "Written exported macro_rules definitions with a common crate:: token spelling. Full token-tree hygiene, alternate macro forms and exact token spans remain unchecked",
        },
    },
    Lint {
        name: "clippy::crosspointer_transmute",
        status: Status::Partial {
            gap: "Written standard transmute calls with resolved source and target types. Renamed functions, macros and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::dbg_macro",
        status: Status::Partial {
            gap: "Written invocations resolved to standard dbg macros, including qualified paths and resolved aliases, with test scope exemptions. Direct identifier calls inside standard print macros support removal of the dbg wrapper. Empty dbg calls forwarded through up to two local expression macros support unit replacements. Other nested and generated invocations, non-root test scopes and other fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::debug_assert_with_mut_call",
        status: Status::Partial {
            gap: "Direct core debug_assert!, debug_assert_eq! and debug_assert_ne! operands, including nested calls, blocks and closure bodies. Worker evidence checks resolved mutable argument and receiver adjustments and records unresolved call sites separately. Local macros, external expansions, await desugaring and calls absent from the mapped assertion operands are unchecked",
        },
    },
    Lint {
        name: "clippy::decimal_bitwise_operands",
        status: Status::Partial {
            gap: "Written decimal integer masks in bitwise and compound assignment operands, including parentheses, blocks, casts, borrows and unary operators. Expanded masks and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::declare_interior_mutable_const",
        status: Status::Partial {
            gap: "Written constants with a resolved standard cell or atomic type. Recognizes active Cell constructors in direct Self and associated-type initializers. Also checks union fields and active variants reached through associated constants. General expansions, full constant evaluation and fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::default_constructed_unit_structs",
        status: Status::Partial {
            gap: "Selected defaults for locally declared derived unit structs, including simple bracketed type qualifiers and corresponding Self types. General name resolution, reexports and generated calls remain incomplete",
        },
    },
    Lint {
        name: "clippy::default_instead_of_iter_empty",
        status: Status::Partial {
            gap: "Written std::iter::Empty::default() or core::iter::Empty::default() calls with no arguments. Worker type evidence confirms the builtin Empty iterator. Generic aliases, imported or unqualified calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::default_numeric_fallback",
        status: Status::Partial {
            gap: "Direct i32 and f64 literals in isolated unused unannotated bindings and independent generic arguments to free functions and methods with ordinary receivers. Includes discarded single-field generic struct and qualified enum constructors, inferred literal results of unused synchronous closures and integer literal matches ending in a wildcard and floating matches with a wildcard arm. The Clippy profile also checks unsuffixed i32 and f64 results of direct synchronous closures in unannotated bindings with explicit outputs or later constraints. Flat standard vec lists of unsuffixed integer or float literals are checked in isolated unused untyped bindings. Other inference origins, other patterns, generated literals, other macro inputs, and custom targets remain unchecked",
        },
    },
    Lint {
        name: "clippy::default_trait_access",
        status: Status::Partial {
            gap: "Written calls through the standard Default trait with a concrete algebraic result. Record updates and immediate field assignments are skipped. Generated calls and fixes are unchecked",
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
        name: "clippy::deref_addrof",
        status: Status::Partial {
            gap: "Written borrows including repeat arrays and projected fields with union adjustment checks. Direct borrow fixes and expanded expressions remain unchecked",
        },
    },
    Lint {
        name: "clippy::derivable_impls",
        status: Status::Partial {
            gap: "Direct standard Default implementations returning supported struct values or a unit enum variant. Enum defaults honor written, configured and package minimum Rust versions. Generic bounds, field-specific derive semantics, other default values and generated implementations are unchecked",
        },
    },
    Lint {
        name: "clippy::derive_ord_xor_partial_ord",
        status: Status::Partial {
            gap: "Written same-type PartialOrd or Ord implementations paired with a resolved built-in derive in the same file. Conditional derives, const and lifetime parameters, multi-file pairs and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::derived_hash_with_manual_eq",
        status: Status::Partial {
            gap: "Written same-type PartialEq implementations paired with a resolved built-in Hash derive in the same file. Conditional derives, const and lifetime parameters, multi-file pairs and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::disallowed_fields",
        status: Status::Partial {
            gap: "Direct field accesses whose worker-proven ADT path and written field name match an exact configured path. Record patterns, aliases, generated expressions and unresolved types are unchecked",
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
        name: "clippy::diverging_sub_expression",
        status: Status::Partial {
            gap: "Written short-circuit right operands beginning with return or continue, containing panic, or consisting directly of a call or method call proven to return never by worker type evidence. Also checks a single break statement inside a labelled block used as a break value. Direct unqualified panic arguments require never-type evidence. Other argument forms, expanded calls and fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::doc_broken_link",
        status: Status::Partial {
            gap: "Simple Markdown HTTP and HTTPS links whose URL spans adjacent line doc comments. Generated doc expressions, block comments, inline code spans, reference links, whitespace-sensitive destinations, nondefault parser settings and automatic edits are unchecked",
        },
    },
    Lint {
        name: "clippy::doc_comment_double_space_linebreaks",
        status: Status::Partial {
            gap: "First hard break in simple written paragraphs. Complex Markdown containers, attributes and additional span highlights are unchecked",
        },
    },
    Lint {
        name: "clippy::doc_include_without_cfg",
        status: Status::Partial {
            gap: "Direct doc attributes using an unqualified include_str with a written string argument. Included content, path validity and expanded attributes are unchecked",
        },
    },
    Lint {
        name: "clippy::doc_lazy_continuation",
        status: Status::Partial {
            gap: "Consecutive lazy list continuations in written line and block documentation, with indentation edits. Nested lists, blockquotes, blank-line container state and full Markdown parsing remain unchecked",
        },
    },
    Lint {
        name: "clippy::doc_link_with_quotes",
        status: Status::Partial {
            gap: "Quoted bracket labels in simple written Markdown. Nested, multiline and sophisticated reference links are unchecked",
        },
    },
    Lint {
        name: "clippy::doc_markdown",
        status: Status::Partial {
            gap: "Written Markdown prose with common code, list fences, headings and links. Conditional documentation, full Markdown structure, configured identifiers, included text and generated docs are unchecked",
        },
    },
    Lint {
        name: "clippy::doc_nested_refdefs",
        status: Status::Partial {
            gap: "Reference definition lines directly inside a written list item or blockquote. Complex Markdown containers and included or generated documentation are unchecked",
        },
    },
    Lint {
        name: "clippy::doc_overindented_list_items",
        status: Status::Partial {
            gap: "Visible continuation indentation after a direct written list item. Nested containers, blockquotes and full Markdown structure are unchecked",
        },
    },
    Lint {
        name: "clippy::doc_paragraphs_missing_punctuation",
        status: Status::Partial {
            gap: "Simple written line and block paragraphs with common terminal marks, fenced examples and list exclusions. Complex Markdown containers, literal attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::doc_suspicious_footnotes",
        status: Status::Partial {
            gap: "Unresolved numeric labels in raw doc attributes and cooked literals containing only newline and backslash escapes, with definitions collected across fragments. Conditional or generated attributes, unsupported escapes, complex Markdown layouts and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::double_comparisons",
        status: Status::Partial {
            gap: "Pairs of written comparisons joining the same simple integer or boolean operands in the same order. Reversed operands, floats, references, overloaded comparisons and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::double_ended_iterator_last",
        status: Status::Partial {
            gap: "Standard last calls on bounded direct ranges and array, slice or Vec iter and iter_mut receivers. Other DoubleEndedIterator sources, mutable-use analysis, drop-order notes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::double_must_use",
        status: Status::Partial {
            gap: "Written reasonless attributes, direct cfg_attr(all(), ...) payloads, and standard ControlFlow with an uninhabited standard Infallible break type and must-use continue payload. Other cfg predicates, aliases, generated attributes, proc-macro output, external declarations and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::double_parens",
        status: Status::Partial {
            gap: "Direct repeated grouping, outer grouping around tuples and single-argument grouping, plus the first written unqualified standard assert_eq argument and substitution-free expressions in invoked same-file single-arm macro_rules templates when local identity resolves uniquely. Whippy emits one finding per identical template source range when Clippy reports once per invocation. Qualified assertion paths, multi-arm or ambiguous templates, substituted expressions, repetitions, shadowed assertions, generated expansion sources and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::drain_collect",
        status: Status::Partial {
            gap: "Direct full-range drain and collection into the same standard type. Indirect bound expressions, generated chains and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::drop_non_drop",
        status: Status::Partial {
            gap: "Direct standard mem::drop calls for proven non-Copy unit structs with no Drop implementation. Unknown types, other struct and enum layouts, nested drop fields, uninhabited Result payloads and the full side-effecting match-arm conditions remain unchecked",
        },
    },
    Lint {
        name: "drop_bounds",
        status: Status::Partial {
            gap: "Written standard Drop path bounds in free-function generic parameters and where clauses. Renamed imports, opaque impl-return bounds, associated items, other item contexts, macro expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "dyn_drop",
        status: Status::Partial {
            gap: "Written standard Drop trait bounds in borrowed free-function parameters and boxed type aliases. Renamed imports, other type contexts, macro expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::duplicate_mod",
        status: Status::Partial {
            gap: "Repeated normalized direct #[path] string values among sibling external module declarations in one source file. Canonical filesystem identity, macro-generated declarations and conditional scopes are unchecked",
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
        name: "clippy::duration_suboptimal_units",
        status: Status::Partial {
            gap: "Written Duration constructor calls with exact integer conversions and MSRV-aware promotion, including day and week units enabled by a direct crate feature. Conditional feature declarations, expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::duration_subsec",
        status: Status::Partial {
            gap: "Written division by an accepted subsecond accessor on a resolved standard Duration with the corresponding constant divisor. Other Duration calculations, aliases without resolved type evidence and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_instant_elapsed",
        status: Status::Partial {
            gap: "Written Instant now subtraction and Sub calls with selected local macro operands. Generated operators and general coercions remain incomplete",
        },
    },
    Lint {
        name: "clippy::manual_is_power_of_two",
        status: Status::Partial {
            gap: "Written unsigned count and bit-mask tests. Expanded operators and macro receivers remain incomplete",
        },
    },
    Lint {
        name: "clippy::manual_string_new",
        status: Status::Partial {
            gap: "Empty literal conversions with standard String results. Macro expansion and aliases remain incomplete",
        },
    },
    Lint {
        name: "clippy::mem_forget",
        status: Status::Partial {
            gap: "Concrete calls to standard forget on drop types or drop fields. Generic drop behavior and generated calls remain incomplete",
        },
    },
    Lint {
        name: "clippy::mismatching_type_param_order",
        status: Status::Partial {
            gap: "Simple impl type arguments on structs, enums and unions. Qualified targets, macro expansion and const generics remain incomplete",
        },
    },
    Lint {
        name: "clippy::missing_assert_message",
        status: Status::Partial {
            gap: "Written standard assertion names and test contexts. Aliases, wrappers and generated calls remain incomplete",
        },
    },
    Lint {
        name: "clippy::missing_inline_in_public_items",
        status: Status::Partial {
            gap: "Written exported functions and selected local implementations. Generated and foreign trait methods remain incomplete",
        },
    },
    Lint {
        name: "clippy::missing_trait_methods",
        status: Status::Partial {
            gap: "Selected explicit trait implementations and scoped Ord versions. Generated implementations and general stability history remain incomplete",
        },
    },
    Lint {
        name: "clippy::multiple_inherent_impl",
        status: Status::Partial {
            gap: "Repeated written inherent blocks on local same-file types, including inline modules and direct test partitions. Aliases, indirect cfg, cross-file identity, first-block notes and nondefault scope settings remain unchecked",
        },
    },
    Lint {
        name: "clippy::mutex_atomic",
        status: Status::Partial {
            gap: "Standard Mutex constructors for bool, pointer-sized integers and mutable raw pointers. Other initializers and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::mutex_integer",
        status: Status::Partial {
            gap: "Standard Mutex constructors for fixed-width integers up to 64 bits. Reassignment and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::non_zero_suggestions",
        status: Status::Partial {
            gap: "Written primitive From conversions on standard NonZero values. Other conversion functions and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::option_as_ref_cloned",
        status: Status::Partial {
            gap: "Written borrowed Option views followed by cloned. Generated chains remain incomplete",
        },
    },
    Lint {
        name: "clippy::panic_in_result_fn",
        status: Status::Partial {
            gap: "Selected direct panic and assertion calls in Result functions. Generated code and secondary notes remain incomplete",
        },
    },
    Lint {
        name: "clippy::partial_pub_fields",
        status: Status::Partial {
            gap: "Written structs without conditional fields. Generated fields and help notes remain incomplete",
        },
    },
    Lint {
        name: "clippy::question_mark_used",
        status: Status::Partial {
            gap: "Written try expressions. Macro expansions and help notes remain incomplete",
        },
    },
    Lint {
        name: "clippy::rc_mutex",
        status: Status::Partial {
            gap: "Written standard Rc and Mutex in fields and function parameters. Generated types, other positions and API configuration remain incomplete",
        },
    },
    Lint {
        name: "clippy::redundant_clone",
        status: Status::Partial {
            gap: "Selected owned String, PathBuf and OsString temporaries and adjacent immutable locals. Covers last-use clone calls in direct push statements and simple assignments. Also removes selected owned conversions on borrowed standard temporaries and arrays. Also checks selected last-use tuple fields and PathBuf clones before standard join with a string literal. General control flow, other field moves, custom types and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::redundant_type_annotations",
        status: Status::Partial {
            gap: "Written local annotations on selected literals, primitive bounds and calls with concrete declared returns. Generic inference, projections and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::set_contains_or_insert",
        status: Status::Partial {
            gap: "Written standard set membership checks followed by insertion of the same value. Complex mutation paths, control flow and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::shadow_reuse",
        status: Status::Partial {
            gap: "Written let initializers and direct Some conditions that reuse a prior binding. Complex patterns, closures and macro scopes remain incomplete",
        },
    },
    Lint {
        name: "clippy::shadow_same",
        status: Status::Partial {
            gap: "Written direct self-bindings with borrow and dereference. Record patterns and macro scopes remain incomplete",
        },
    },
    Lint {
        name: "clippy::shadow_unrelated",
        status: Status::Partial {
            gap: "Written let bindings with unrelated initializers, single Some bindings in match, if let and while let over literal values, and single array closure parameters in direct let initializers. General pattern and macro scopes remain incomplete",
        },
    },
    Lint {
        name: "clippy::std_instead_of_alloc",
        status: Status::Partial {
            gap: "Direct std paths for String, Vec, Box, Rc, Arc and Cow. Grouped imports, other reexports and general MSRV checks remain open",
        },
    },
    Lint {
        name: "clippy::std_instead_of_core",
        status: Status::Partial {
            gap: "Direct std paths for Ordering, Option, Result, Duration, PhantomData and NonZeroU8. Grouped imports, other reexports and general MSRV checks remain open",
        },
    },
    Lint {
        name: "clippy::str_split_at_newline",
        status: Status::Partial {
            gap: "Written trim and split chains with literal newlines. Constant evaluation and macro receivers remain incomplete",
        },
    },
    Lint {
        name: "clippy::str_to_string",
        status: Status::Partial {
            gap: "Direct string slice conversions and selected inferred function items. Complex coercions and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::string_lit_as_bytes",
        status: Status::Partial {
            gap: "Short written ASCII literals and selected owned conversions. Macro inputs and indirect match contexts remain incomplete",
        },
    },
    Lint {
        name: "clippy::string_lit_chars_any",
        status: Status::Partial {
            gap: "Written literal strings compared against local bindings. Generated predicates remain incomplete",
        },
    },
    Lint {
        name: "clippy::suspicious_xor_used_as_pow",
        status: Status::Partial {
            gap: "Written integer operands with decimal right literals. Local macro expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::try_err",
        status: Status::Partial {
            gap: "Explicit Err propagation through Result and selected Poll shapes. Procedural macro arguments and unstable try blocks remain unchecked",
        },
    },
    Lint {
        name: "clippy::tuple_array_conversions",
        status: Status::Partial {
            gap: "Written ordered projections and single-use destructured bindings with matching inferred shapes and element types. More complex bases, generated expressions and unresolved lengths remain unchecked",
        },
    },
    Lint {
        name: "clippy::unchecked_time_subtraction",
        status: Status::Partial {
            gap: "Written binary subtraction and resolved standard Sub::sub for standard Instant minus Duration or Duration minus Duration. Proven direct Duration constructor values suppress safe pairs and identify known underflow; named constants, indirect constructor arguments, expanded operators, manual Instant::elapsed, suggestions and unresolved operand types remain unchecked",
        },
    },
    Lint {
        name: "clippy::eager_transmute",
        status: Status::Partial {
            gap: "Guarded local projections, range contains checks and lazy edits on standard transmute calls. Renamed functions, complex indexes, opaque macros and incomplete validity ranges remain partial",
        },
    },
    Lint {
        name: "clippy::elidable_lifetime_names",
        status: Status::Partial {
            gap: "One unbounded impl lifetime used exactly once in its self type, including trait impls. Impl blocks with multiple lifetime parameters, lifetime bounds, where uses, repeated references, macro token trees, nested same-name lifetime shadowing, automatic edits and other lifetime contexts are unchecked",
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
        name: "clippy::empty_enum_variants_with_brackets",
        status: Status::Partial {
            gap: "Written empty record and non-public tuple variants with no known bare use. Aliased or expanded constructor values and effective visibility are unchecked",
        },
    },
    Lint {
        name: "clippy::empty_enums",
        status: Status::Partial {
            gap: "Written enums with an empty variant list and no direct conditional attributes. Generated enums and help text are unchecked",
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
            gap: "Written item attributes separated from their item by blank lines outside comments. Consumed derives are excluded. Conditional attribute expansion and edits are unchecked",
        },
    },
    Lint {
        name: "clippy::empty_loop",
        status: Status::Partial {
            gap: "Direct empty loop expressions including labels and bodies containing only comments or semicolons. Written panic handlers are excluded. Generated loops, configuration-dependent emptiness and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::empty_structs_with_brackets",
        status: Status::Partial {
            gap: "Written tuple and record structs with empty field lists. Expanded declarations, conditional fields and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::enum_clike_unportable_variant",
        status: Status::Partial {
            gap: "Pointer-sized enum discriminants outside the portable 32-bit range, including literals and selected binary or named values evaluated by the worker. Target-width gating, implicit values, macros and unresolved expressions remain unchecked",
        },
    },
    Lint {
        name: "clippy::enum_glob_use",
        status: Status::Partial {
            gap: "Private written globs of std or core cmp Ordering and root enums imported through self or crate, with same-module uses and simple explicit imports. Other enum paths, aliases, external modules, resolution-sensitive paths, generated uses and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::enum_variant_names",
        status: Status::Partial {
            gap: "Written non-public enums with at least three variants. Conditional variants, configured thresholds, effective reachability and generated names are unchecked",
        },
    },
    Lint {
        name: "clippy::eq_op",
        status: Status::Partial {
            gap: "Written scalar and structural equality, including bounded integer folding, repeated field and collection operands, and mirrored Boolean comparisons. Standard equality and inequality assertions include debug variants and fixed operands in selected local templates. Other generated expressions, arbitrary equivalence and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::erasing_op",
        status: Status::Partial {
            gap: "Written primitive integer multiplication, bitwise AND and division with a zero operand on the erasing side. Overloaded multiplication requires one literal zero and the same resolved ADT for the other operand and result after peeling references. Other overloaded operators and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::err_expect",
        status: Status::Partial {
            gap: "Written Result::err().expect() chains when the success type implements Debug, respecting function-level MSRV. Generated and qualified calls, workspace MSRV and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::excessive_nesting",
        status: Status::Partial {
            gap: "Written block expressions whose block-ancestor depth exceeds the configured nonzero literal threshold. Inline item nesting, non-inline module resets and macro provenance are unchecked",
        },
    },
    Lint {
        name: "clippy::excessive_precision",
        status: Status::Partial {
            gap: "Written f32 and f64 decimals with surplus significant digits. Includes selected standard vec! and println! decimal edits. Custom thresholds, other macros and general suggestions remain incomplete",
        },
    },
    Lint {
        name: "clippy::exit",
        status: Status::Partial {
            gap: "Direct fully qualified standard process::exit calls with one argument in free functions other than main, with builtin resolution. Macro expansions, imported aliases, non-qualified paths and generated calls are unchecked",
        },
    },
    Lint {
        name: "clippy::expect_fun_call",
        status: Status::Partial {
            gap: "Eager calls and standard format messages on Option and Result with lazy panic edits. Custom string adapters, mixed macro expressions and expansion-only calls remain unchecked",
        },
    },
    Lint {
        name: "clippy::expect_used",
        status: Status::Partial {
            gap: "Option and Result calls in the source and in macro arguments. Qualified calls inside macros, derive and procedural macros, exact test scopes and target agreement are missing",
        },
    },
    Lint {
        name: "clippy::explicit_auto_deref",
        status: Status::Partial {
            gap: "Written dereferences with concrete reference targets, resolved field access, callable parameters, closure outputs and constructor fields, plus selected nested borrows, typed match arms and generic Deref returns. General inferred coercions, expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::explicit_counter_loop",
        status: Status::Partial {
            gap: "Written for loops with one unconditional integer increment, direct initializers or resets and review-only enumerate, zip or take suggestions. Complex aliasing, macro expansion and arbitrary iterator implementations remain unchecked",
        },
    },
    Lint {
        name: "clippy::needless_for_each",
        status: Status::Partial {
            gap: "Written direct Iterator for_each calls on standard container iterator methods with closure arguments. Includes loop edits and separate return edits for supported bodies. Generated calls and uncertain receiver types remain unchecked",
        },
    },
    Lint {
        name: "clippy::explicit_into_iter_loop",
        status: Status::Partial {
            gap: "Written standard IntoIterator method calls used directly as for iterables with proven receiver adjustments, including explicit shared or mutable reference implementations in the receiver type's declaration block. Macro receivers, UFCS, chained calls and uncertain adjustments remain unchecked",
        },
    },
    Lint {
        name: "clippy::case_sensitive_file_extension_comparisons",
        status: Status::Partial {
            gap: "Written standard str ends_with comparisons on string receivers and eligible extension literals. Includes MSRV-sensitive review suggestions and excludes case-normalized receivers. Generated expressions and custom receivers remain unchecked",
        },
    },
    Lint {
        name: "clippy::explicit_iter_loop",
        status: Status::Partial {
            gap: "Written iter or iter_mut calls in for loops over resolved standard containers, slices and arrays under the pinned default reborrow policy. Local borrowed iteration checks projected iterator equality and edits simple names. Box, generated receivers, alternate reborrow settings and general fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::explicit_write",
        status: Status::Partial {
            gap: "Direct unwraps of writes or write_fmt calls with standard stream constructors and written format arguments. Stored streams, generated call chains and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::extend_with_drain",
        status: Status::Partial {
            gap: "Direct vector extend with a second vector drained over a standard full range. Generated chains and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::extra_unused_lifetimes",
        status: Status::Partial {
            gap: "Written function signatures, impl lifetimes and higher-ranked type binders. Trait implementation methods, explicitly ABI-tagged functions, where predicate binders, types from macros and fixes are excluded",
        },
    },
    Lint {
        name: "clippy::extra_unused_type_parameters",
        status: Status::Partial {
            gap: "Type parameters absent from written names in direct function signatures, bounds, where clauses and macro token streams. Exported API policy, hygiene, precise semantic uses and some private-bound decisions remain unmodeled",
        },
    },
    Lint {
        name: "clippy::field_reassign_with_default",
        status: Status::Partial {
            gap: "Consecutive written field assignments after standard Default initialization, with visibility, Copy and Drop checks. Same-name RHS uses are conservatively excluded. Expanded bindings and initializer notes remain unchecked",
        },
    },
    Lint {
        name: "clippy::field_scoped_visibility_modifiers",
        status: Status::Partial {
            gap: "Written named and tuple struct fields with restricted visibility other than self. Generated fields and help text remain unchecked",
        },
    },
    Lint {
        name: "clippy::filter_map_bool_then",
        status: Status::Partial {
            gap: "Written Iterator::filter_map closures returning the standard boolean then with a closure on Copy items. Generated callbacks and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::filter_map_identity",
        status: Status::Partial {
            gap: "Resolved Iterator::filter_map with direct identity bindings and the standard identity function. Record destructuring, binding chains, macros and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::filter_next",
        status: Status::Partial {
            gap: "Resolve the adjacent filter and next or next_back calls to the standard iterator traits. Global or manifest MSRV and atypical custom filter methods are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::flat_map_identity",
        status: Status::Partial {
            gap: "Resolved Iterator::flat_map with untyped direct identity bindings and the standard identity function. Record destructuring, binding chains, macros and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::float_cmp",
        status: Status::Partial {
            gap: "Written scalar and array equality or inequality with resolved float types. General constant evaluation, generated comparisons and complex suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::pointer_format",
        status: Status::Partial {
            gap: "Written standard formatting macros with pointer specifiers and Debug values containing pointers. Generated macros, custom formatters and cross-crate derivation remain incomplete",
        },
    },
    Lint {
        name: "clippy::index_refutable_slice",
        status: Status::Partial {
            gap: "Written if-let slice bindings with shared borrows and formatting arguments. Patterns longer than 4096 elements, general constant expressions, complex macros and generated bindings remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_safety_comment",
        status: Status::Partial {
            gap: "Written safety comments on safe items, statements and tail expressions. Generated code and nondefault comment placement settings remain incomplete",
        },
    },
    Lint {
        name: "clippy::manual_ilog2",
        status: Status::Partial {
            gap: "Written integer ilog calls and unsigned fixed-width leading-zero subtraction. Generated operations and complex receiver expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::expl_impl_clone_on_copy",
        status: Status::Partial {
            gap: "Written Clone implementations on Copy types declared in the same file. Generated implementations, cross-file declarations and complex generic obligations remain incomplete",
        },
    },
    Lint {
        name: "clippy::float_cmp_const",
        status: Status::Partial {
            gap: "Named literal floats in strict comparisons and direct core assert_eq and assert_ne calls, plus selected named float array pairs. Debug assertion spans, computed constants and repeated arrays remain incomplete",
        },
    },
    Lint {
        name: "clippy::float_equality_without_abs",
        status: Status::Partial {
            gap: "Written strict comparisons of floating-point subtraction with a resolved primitive EPSILON constant. Expanded comparisons and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::fn_params_excessive_bools",
        status: Status::Partial {
            gap: "Written free Rust functions with bare bool parameters and configured threshold. Associated functions, generated signatures and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::fn_to_numeric_cast",
        status: Status::Partial {
            gap: "Written path operands resolved as function items or function pointers cast to i64, u64, i128, u128 or isize on the current 64-bit target. usize, other destinations, non-path expressions, macros, unresolved types, cross-target widths and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::fn_to_numeric_cast_any",
        status: Status::Partial {
            gap: "Function items, typed function pointers and explicit function pointer casts to written primitive integers including usize. Aliases, expanded casts, inferred targets and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::fn_to_numeric_cast_with_truncation",
        status: Status::Partial {
            gap: "Written path operands resolved as function items or function pointers cast to i8, u8, i16, u16, i32 or u32 on the current 64-bit target. usize, other destinations, non-path expressions, macros, unresolved types, cross-target widths and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::for_kv_map",
        status: Status::Partial {
            gap: "Direct two-binding loops over borrowed standard HashMap or BTreeMap values, including iter() and iter_mut(), with a wildcard or unused underscore binding. Written macro arguments count as uses. Shadowing, further macro expansion, complex patterns, other iteration shapes, generated loops and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::for_unbounded_range",
        status: Status::Partial {
            gap: "Check an open-ended integer or character range when the loop body has no recognized exit. Some generated and indirect divergent paths can be missed. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::forget_non_drop",
        status: Status::Partial {
            gap: "Direct standard mem::forget calls for proven non-Copy unit structs with no Drop implementation. Unknown types, other layouts and nested drop fields remain unchecked",
        },
    },
    Lint {
        name: "clippy::format_in_format_args",
        status: Status::Partial {
            gap: "Written standard formatting calls and same-file macro_rules wrappers marked clippy::format_args that forward a token tail to println. Wrapper recognition requires one unambiguous local definition with a leading expr capture and repeated tt tail. Other wrapper shapes, generated formats, debug placeholders and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::format_push_string",
        status: Status::Partial {
            gap: "Written standard format calls borrowed directly into String push_str or added with +=. Conditional format arguments, stored values, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::four_forward_slashes",
        status: Status::Partial {
            gap: "Ordinary four-slash lines before written items. Generated items and unusual comment placement are unchecked",
        },
    },
    Lint {
        name: "clippy::from_over_into",
        status: Status::Partial {
            gap: "Written Into implementations with a resolved non-opaque target and no blanket From on the source. Supports written local MSRV overrides. Package MSRV, generated implementations and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::from_raw_with_void_ptr",
        status: Status::Partial {
            gap: "Direct standard Box, Rc, Arc and Weak from_raw calls whose pointer cast, named function parameter or preceding same-function let initializer spells c_void. Resolved type aliases, some import forms, standard item identity and generated calls are unchecked",
        },
    },
    Lint {
        name: "clippy::from_str_radix_10",
        status: Status::Partial {
            gap: "Direct primitive integer from_str_radix calls with a literal radix of ten outside constant contexts. Aliased functions, macro expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::get_first",
        status: Status::Partial {
            gap: "Written slice and VecDeque get calls with literal zero. Named indices, generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::get_last_with_len",
        status: Status::Partial {
            gap: "Written slice and VecDeque get calls using len minus one on a repeated path, field or standard literal index. Other receiver expressions, generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::get_unwrap",
        status: Status::Partial {
            gap: "Written get and get_mut followed by unwrap on slice or Vec paths. Maps, deques, complex receivers and generated calls remain unchecked",
        },
    },
    Lint {
        name: "clippy::identity_op",
        status: Status::Partial {
            gap: "Written primitive integer arithmetic and bitwise identities with direct operands, including multiplication-by-one edits retaining resolved constant paths. Expanded operators, target-dependent limits and other fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::if_let_mutex",
        status: Status::Partial {
            gap: "Direct if-let conditions and branch calls using the same written receiver when worker evidence proves both receivers are the standard Mutex. Edition 2024 is excluded. Equivalent aliases, nested closure flow, and other control-flow shapes remain unchecked",
        },
    },
    Lint {
        name: "clippy::if_not_else",
        status: Status::Partial {
            gap: "Direct inequality and negation in standalone two-way decisions. Generated comparisons, trait resolution and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::if_then_some_else_none",
        status: Status::Partial {
            gap: "Written if expressions with a standard Some true tail and a sole standard None false tail, honoring configured, manifest and scoped minimum Rust versions. Escaping control flow, const contexts, generated branches and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::if_same_then_else",
        status: Status::Partial {
            gap: "Adjacent written blocks with matching gap comments, identical tokens, swapped path comparisons, primitive commutative path operations or renamed loop locals. Let conditions, general semantic equivalence, generated branches and secondary locations are unchecked",
        },
    },
    Lint {
        name: "clippy::ifs_same_cond",
        status: Status::Partial {
            gap: "Repeated stable written conditions and selected literal contains calls on immutable local String initializers. General method resolution, indirect bindings, expanded branches and secondary diagnostic locations remain unchecked",
        },
    },
    Lint {
        name: "clippy::ignore_without_reason",
        status: Status::Partial {
            gap: "Bare written ignore annotations in active source. Generated attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::ignored_unit_patterns",
        status: Status::Partial {
            gap: "Untyped wildcard lets with unit initializers and explicit borrows. Other patterns, inferred references and macro expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::impl_hash_borrow_with_str_and_bytes",
        status: Status::Partial {
            gap: "Same-scope implementations with qualified or directly imported Hash and qualified Borrow<str> and Borrow<[u8]>. Aliases, cross-module implementations, generic normalization and resolved trait identity are unchecked",
        },
    },
    Lint {
        name: "clippy::implicit_clone",
        status: Status::Partial {
            gap: "Resolved clone-like method calls on algebraic types with the same cloneable result. Generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::implicit_return",
        status: Status::Partial {
            gap: "Written final expression leaves in functions with explicit return types and in closures, including if/else branches, match arms, async bodies and awaited leaves, plus valued breaks targeting tail loop expressions including labeled outer targets. Unknown tail types are reported unresolved. Outer async block diagnostics, macro expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::implicit_saturating_add",
        status: Status::Partial {
            gap: "Written guarded unit increments of primitive integers at known maxima. Expanded conditions, arbitrary constant evaluation and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::implicit_saturating_sub",
        status: Status::Partial {
            gap: "Written guarded unit decrements and unsigned conditional differences of stable operands. Macro expansions, side-effecting operands, package MSRV and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::implied_bounds_in_impls",
        status: Status::Partial {
            gap: "Direct supertraits in impl Trait bounds with resolved identities, positional type arguments, defaults and associated name collision checks. Where clauses, general normalization, lifetime and const arguments, macro expansion and fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::imprecise_flops",
        status: Status::Partial {
            gap: "Written primitive exponential subtraction and logarithms of sums with literal one or named literal constants. Also checks primitive cube-root powf exponents and three written hypotenuse forms. General computed constants, macro expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::impossible_comparisons",
        status: Status::Partial {
            gap: "Opposing comparisons on a stable local with matching integer bound types, literal strings, chars, integer arrays or selected float constants. Complex expressions, expanded comparisons and other constant forms remain unchecked",
        },
    },
    Lint {
        name: "clippy::incompatible_msrv",
        status: Status::Partial {
            gap: "Written MSRV overrides on selected standard calls, types and variants use resolved sysroot stability, including const methods, const calls through local function items, written assertion operands and selected local macro templates. Explicit clippy.toml settings cover Option::is_none_or. Package rust-version, inherited metadata, function pointers, tests, conditional attributes and nested expansion remain incomplete",
        },
    },
    Lint {
        name: "clippy::inconsistent_digit_grouping",
        status: Status::Partial {
            gap: "Written decimal integer and fractional groups. Exponent groups, expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::inconsistent_struct_constructor",
        status: Status::Partial {
            gap: "Reordered shorthand fields of inline local struct definitions and direct parent imports. Other paths, expanded fields and explicit initializer mode are unchecked",
        },
    },
    Lint {
        name: "clippy::indexing_slicing",
        status: Status::Partial {
            gap: "Direct array, slice, Vec and local types with inherent get returning Option. String literal keys on owned or explicitly dereferenced standard HashMap<String, usize> parameters. Implicitly borrowed map receivers stay quiet. Other map types and key expressions remain unchecked. Honors written const and test exemptions and conventional tests/ roots. External test module inheritance, generated access, custom external types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::ineffective_bit_mask",
        status: Status::Partial {
            gap: "Ordered comparisons with fixed-width unsigned OR and XOR masks and known thresholds. Signed values, pointer widths, expanded code and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::ineffective_open_options",
        status: Status::Partial {
            gap: "The standard append and write setters both have to receive a literal true. Proof of standard setters can omit matches on foreign extension chains. Generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::infallible_destructuring_match",
        status: Status::Partial {
            gap: "Simple let initializers returning their sole tuple-constructor binding from a resolved tuple struct or single-variant enum, including rest and reference binding modifiers. Uninhabited alternatives, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::infallible_try_from",
        status: Status::Partial {
            gap: "Written TryFrom implementations with a resolved never type or an empty error enum that can be exhaustively matched. Other uninhabited types, generated impls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::infinite_iter",
        status: Status::Partial {
            gap: "Standard repeat calls, open ranges, cycles, chains, pairs of infinite iterators zipped together and selected adapters including flat_map on an infinite receiver. Checks exhausting consumers and selected written collection targets. Inferred collection targets, aliases, branch-dependent finiteness and macro expansions are incomplete",
        },
    },
    Lint {
        name: "clippy::infinite_loop",
        status: Status::Partial {
            gap: "Written loops in synchronous bodies, async functions and directly awaited async blocks. Checks branch exits, nested label transfers and typed diverging calls. Includes bounded expansion of supported standard and local declarative macros in written loops. Indirect async ownership, other macro contexts and suggested edits remain unchecked",
        },
    },
    Lint {
        name: "clippy::inherent_to_string",
        status: Status::Partial {
            gap: "Safe inherent methods named to_string with an implicit self receiver, no explicit arguments or type parameters, and a resolved standard String return. Lifetime parameters, expanded methods and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::inherent_to_string_shadow_display",
        status: Status::Partial {
            gap: "The same directly written inherent method shape when its owner type resolves to standard Display. Lifetime parameters, expanded methods and fixes are unchecked",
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
        name: "clippy::inline_modules",
        status: Status::Partial {
            gap: "Written unconditional inline modules. Conditional modules, path overrides, generated modules and file move help remain unchecked",
        },
    },
    Lint {
        name: "clippy::inline_trait_bounds",
        status: Status::Partial {
            gap: "Nonempty inline trait bounds on type and lifetime parameters of written free functions and associated methods, with multipart machine edits into an existing or new where clause. Foreign declarations, automatically derived ancestry, expanded macros and bounds on other item kinds are excluded",
        },
    },
    Lint {
        name: "clippy::inspect_for_each",
        status: Status::Partial {
            gap: "Direct standard Iterator inspect followed by for_each. Callback rewriting, method aliases, custom iterator methods and generated calls are unchecked",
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
        name: "clippy::integer_division_remainder_used",
        status: Status::Partial {
            gap: "Written primitive integer division and remainder operators, including assignment forms and reference operands. Macro expansions, unresolved types and custom operands are unchecked",
        },
    },
    Lint {
        name: "clippy::into_iter_on_ref",
        status: Status::Partial {
            gap: "Resolved IntoIterator methods on visibly borrowed arrays, slices and standard containers, plus direct calls returning standard Rc or Arc slices, Path or PathBuf. Other implicit receivers, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::invalid_upcast_comparisons",
        status: Status::Partial {
            gap: "Written comparisons against typed constants after value-preserving fixed-width integer widening. Wrapping, narrowing, pointer-width and generated or macro-owned operands are unchecked",
        },
    },
    Lint {
        name: "clippy::invalid_regex",
        status: Status::Partial {
            gap: "Direct literal strings passed to a dependency-resolved regex::Regex::new. Escaped cooked strings, Unicode character classes, constants, RegexBuilder, RegexSet, bytes regex constructors, translation errors and macro expansion are unchecked",
        },
    },
    Lint {
        name: "clippy::inverted_saturating_sub",
        status: Status::Partial {
            gap: "Reversed unsigned conditional subtraction with a zero alternative, including repeated arithmetic on simple names and integer literals of one unsigned type. Calls, mixed types, expanded expressions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::invisible_characters",
        status: Status::Partial {
            gap: "Written string and character expressions with soft hyphen, zero-width space or word joiner, including simple arguments to resolved standard formatting macros. Other macro inputs, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::io_other_error",
        status: Status::Partial {
            gap: "Direct standard Error::new(ErrorKind::Other, value) calls are checked. Aliased constructors, non-direct ErrorKind expressions, MSRV variation and expanded calls are unchecked",
        },
    },
    Lint {
        name: "clippy::ip_constant",
        status: Status::Partial {
            gap: "Written literal arguments to resolved standard IPv4 and IPv6 constructors for localhost and unspecified addresses, plus IPv4 broadcast. Nonliteral and generated expressions, constants, and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::is_digit_ascii_radix",
        status: Status::Partial {
            gap: "Written resolved char::is_digit calls with literal radix ten or sixteen and primitive-character evidence. Named constants, other radix expressions, macro expansions, MSRV and fixes remain unchecked",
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
        name: "clippy::iter_cloned_collect",
        status: Status::Partial {
            gap: "Direct array, slice or standard Vec iter().cloned() or copied().collect() chains whose element type matches the standard Vec result. Other adapters, custom collection shapes, generated chains and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_count",
        status: Status::Partial {
            gap: "Direct standard collection iter, values, keys or into_iter followed by count. Chained adapters and custom collection types are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_filter_is_ok",
        status: Status::Partial {
            gap: "Direct Result predicates and simple written closures on standard iterators only. Expanded predicates and more complex closure bodies remain unchecked",
        },
    },
    Lint {
        name: "clippy::iter_filter_is_some",
        status: Status::Partial {
            gap: "Direct Option predicates and simple written closures on standard iterators only. Expanded predicates and more complex closure bodies remain unchecked",
        },
    },
    Lint {
        name: "clippy::iter_kv_map",
        status: Status::Partial {
            gap: "Written HashMap and BTreeMap iter and into_iter calls followed by Iterator map, flat_map or filter_map with a supported tuple parameter. Named callbacks, generated calls and rewrites are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_next_loop",
        status: Status::Partial {
            gap: "Check that a written next call in the iterable position resolves to the standard Iterator trait. Qualified calls and generated loops are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_next_slice",
        status: Status::Partial {
            gap: "Direct iter or iter_mut followed by next on arrays, Vec values and literal open-ended slice ranges. Plain borrowed slices are excluded. Nonzero mutable range fixes, other indexing, loop exclusions and macro expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::iter_nth",
        status: Status::Partial {
            gap: "Accept standard iteration on slices, Vec and VecDeque, including a receiver adjusted to a slice. Calls involving custom iter methods on slice-adjusting receivers are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_nth_zero",
        status: Status::Partial {
            gap: "Check the zero count on Iterator::nth and defer slice-like iter().nth() chains to iter_nth. Associated functions, some constant expressions and generated calls are unchecked. General macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_out_of_bounds",
        status: Status::Partial {
            gap: "Standard skip and take with literal or immutable local counts on array iterators, direct vec literals, empty and once. Array into_iter, named constants and expanded calls remain unchecked",
        },
    },
    Lint {
        name: "clippy::iter_overeager_cloned",
        status: Status::Partial {
            gap: "Resolved iterators over references to non-Copy items. Delayed cloning edits cover last, next, nth, flatten, filter and find. Take and skip have diagnostics only. Parenthesized clone calls and other adapters remain partial",
        },
    },
    Lint {
        name: "clippy::iter_over_hash_type",
        status: Status::Partial {
            gap: "Written for loops over resolved standard HashMap, HashSet and their standard iterator, key, value and drain types, including references and aliases. Wrapped iterators and generated loops are unchecked",
        },
    },
    Lint {
        name: "clippy::iter_skip_next",
        status: Status::Partial {
            gap: "Check that the adjacent skip and next calls belong to Iterator. A custom skip returning a standard iterator may be treated differently upstream. General macro expansion and fixes are unchecked",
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
        name: "clippy::join_absolute_paths",
        status: Status::Partial {
            gap: "Standard Path and PathBuf joins with a directly written slash or backslash prefix are checked. Computed paths, target-specific normalization and expanded calls are unchecked",
        },
    },
    Lint {
        name: "clippy::just_underscores_and_digits",
        status: Status::Partial {
            gap: "Identifier patterns made only of ASCII underscores and digits in free functions and impl methods. Closure parameters, trait defaults, generated patterns and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::large_const_arrays",
        status: Status::Partial {
            gap: "Checks written arrays in const items and tuple members using known element or array layouts. Aliases, arrays hidden in user-defined types and inferred declarations are unchecked",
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
        name: "clippy::legacy_numeric_constants",
        status: Status::Partial {
            gap: "Resolved legacy constants, imports and integer bound methods with MSRV guards and associated constant edits. General generated paths, cross-file aliases and glob imports remain partial",
        },
    },
    Lint {
        name: "clippy::len_without_is_empty",
        status: Status::Partial {
            gap: "Public length methods including simple same-scope trait inheritance and direct public type aliases. Cross-file methods, generic aliases, re-exports and conditional methods remain incomplete",
        },
    },
    Lint {
        name: "clippy::len_zero",
        status: Status::Partial {
            gap: "Written length comparisons on standard and custom receivers with inherent or dynamic trait methods, local literal macro bounds, range MSRV and is_empty edits. Nested macro expansions and general stability history remain partial",
        },
    },
    Lint {
        name: "clippy::let_and_return",
        status: Status::Partial {
            gap: "Direct untyped local bindings returned immediately from a written block without intervening comments, including pre-2024 calls with proven region-free outputs. Direct macro initializers, unresolved or region-bearing outputs before Rust 2024, destructuring, generated code and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::let_underscore_future",
        status: Status::Partial {
            gap: "Direct untyped wildcard let statements with an initializer proven to implement Future. Typed discards, nested patterns, macros and unavailable type answers remain unchecked",
        },
    },
    Lint {
        name: "clippy::let_underscore_lock",
        status: Status::Partial {
            gap: "Direct wildcard let initializers whose worker-proven type contains an exact parking_lot lock_api guard path. Standard locks are handled by rustc's separate lint; unrecognized aliases and custom guard types remain unchecked",
        },
    },
    Lint {
        name: "clippy::let_underscore_must_use",
        status: Status::Partial {
            gap: "Statements in the source. Macro arguments and definitions are missed",
        },
    },
    Lint {
        name: "clippy::let_unit_value",
        status: Status::Partial {
            gap: "Direct written local initializers with worker-proven unit type. Direct unit literals and explicit unit annotations are skipped. Also checks discarded unit calls, blocks and if expressions with assignment prefix removals. Generic output inference, other assignments, expansions and local binding fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::let_with_type_underscore",
        status: Status::Partial {
            gap: "Written let statements with a top-level underscore type. Generated statements and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::lines_filter_map_ok",
        status: Status::Partial {
            gap: "Direct standard io::Lines flatten, filter_map(Result::ok) and flat_map(Result::ok), including a one-parameter closure calling standard Result::ok. Aliases, generated calls and MSRV are unchecked",
        },
    },
    Lint {
        name: "clippy::linkedlist",
        status: Status::Partial {
            gap: "Direct standard LinkedList in non-exported declarations. Export reachability through re-exports, explicit allocators, local annotations, generated types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::lint_groups_priority",
        status: Status::Partial {
            gap: "Direct lint and known Rust or Clippy group entries in package and workspace lint tables are checked for differing levels at equal priorities. Unknown compiler groups, duplicate conflict detail, unusual quoted or inline table forms and compiler parsing diagnostics are unchecked",
        },
    },
    Lint {
        name: "clippy::literal_string_with_formatting_args",
        status: Status::Partial {
            gap: "Written strings with local captures and format specifiers, including grouped placeholders. Nested format fields, malformed syntax, macro expansion and exact MIR local visibility remain unchecked",
        },
    },
    Lint {
        name: "clippy::lossy_float_literal",
        status: Status::Partial {
            gap: "Written non-exponential f32 and f64 literals rounding to a different whole-number spelling. Expanded literals and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::macro_metavars_in_unsafe",
        status: Status::Partial {
            gap: "Written exported macro_rules definitions with a direct written invocation of a single-arm macro and metavariable tokens inside a written unsafe block. Multi-arm dispatch, expansion provenance, some cross-invocation reuse and compiler hygiene remain unchecked",
        },
    },
    Lint {
        name: "clippy::main_recursion",
        status: Status::Partial {
            gap: "Direct zero-argument main calls in a directly written main body when the source does not declare no_std. Resolution of a shadowing main, macro-generated calls, alternate entry-point attributes and other executable entry shapes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_abs_diff",
        status: Status::Partial {
            gap: "Written if expressions whose branches subtract the same two operands in opposite orders, for matching primitive integers or standard Duration. Stable paths, literals, repeated written sums and shared references are covered, with resolved Type evidence. Effective MSRV gating, mismatched operands, other computed expressions, custom overloaded types, plain signed subtraction, macros, unresolved types and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_assert",
        status: Status::Partial {
            gap: "Single-line conditions with a direct panic! using one string literal and no else branch. Shadowing is conservatively excluded when a preceding visible panic macro definition is in the enclosing syntax scope; semantic macro resolution, edits, expansions, non-string panic arguments and multiline conditions are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_async_fn",
        status: Status::Partial {
            gap: "One async block tail with an opaque standard Future return and directly written lifetime bounds. Complex captures, aliases and generated signatures remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_bit_width",
        status: Status::Partial {
            gap: "Matching primitive integer BITS subtraction from leading_zeros with written aliases and the Rust 1.97 minimum. Generated code and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_bits",
        status: Status::Partial {
            gap: "Standard size_of multiplied by literal eight in either order with a resolved integer or bare integer alias. Standalone statements and direct let initializers include BITS edits preserving the written type. Associated types, generic alias arguments, constant expressions, macros and other edit contexts remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_c_str_literals",
        status: Status::Partial {
            gap: "Written cooked string and byte-string literals ending in `\\0` or `\\x00` when followed by as_ptr in edition 2021 or later and at an MSRV supporting C string literals. CStr constructor forms and macro expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_checked_ops",
        status: Status::Partial {
            gap: "Direct nonzero guards on explicitly typed unsigned parameters followed by division in the then block. Else guards, assignments, aliases, nested control flow and side effects are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_clamp",
        status: Status::Partial {
            gap: "Integer comparisons, guarded matches, adjacent assignments and standard min and max chains with proven ordered bounds. Checks ordered f32 and f64 bounds in value branches and nested primitive min/max calls. Floating method chains, configurations outside the source file and fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::manual_clear",
        status: Status::Partial {
            gap: "Direct truncate(0) calls on standard Vec, VecDeque, String and OsString values. Other collection operations, generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_contains",
        status: Status::Partial {
            gap: "A direct `any()` closure comparing its single binding for equality. Iterator resolution, reference adjustments, negated predicates and equality side effects are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_dangling_ptr",
        status: Status::Partial {
            gap: "Direct positive integer literals up to the resolved alignment of sized raw pointer targets, including inferred pointees, and matching primitive align_of calls. Indirect constants, expanded casts and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_div_ceil",
        status: Status::Partial {
            gap: "Written integer division with one-less adjustments, including an identical explicitly typed shared reference parameter to a primitive unsigned divisor and a zero-argument same-file declarative divisor macro whose selected expansion is one integer literal. Other reference forms, aliases, other macro shapes, external macro definitions and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_filter",
        status: Status::Partial {
            gap: "Option match, if let and and_then predicates with identity payloads and filter edits. Implicit reference receivers, complex captures, coercions and macro expansions remain partial",
        },
    },
    Lint {
        name: "clippy::manual_filter_map",
        status: Status::Partial {
            gap: "Standard Iterator filter and map calls with corresponding Option or Result callbacks, including simple fields and one-argument functions. Pattern matching, general equivalence, side effects and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_find",
        status: Status::Partial {
            gap: "Direct returns of Some with one binding in a for loop. Mixed bindings and subpatterns are skipped. Type aliases, complex control flow and extraction side effects remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_find_map",
        status: Status::Partial {
            gap: "Standard Iterator find followed by Option map on corresponding Option or Result callbacks, including simple fields and one-argument functions. Pattern matching, general equivalence, side effects and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_flatten",
        status: Status::Partial {
            gap: "For loops over standard Option or Result items whose body contains one direct if let Some or Ok branch with one identifier binding. Wildcard and nested patterns, else branches, mutation, macros and general control flow are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_hash_one",
        status: Status::Partial {
            gap: "Adjacent written build_hasher, one hash with a mutable hasher borrow, and one finishing call when all three resolve to their standard traits. Reused hashers, nonadjacent statements, macro expansions and MSRV settings remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_ignore_case_cmp",
        status: Status::Partial {
            gap: "ASCII equality and inequality with matching conversions or literals on characters, bytes, strings, byte slices, vectors and OS strings. Written receiver edits preserve borrowing. Expansion-only comparisons and unresolved receivers remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_inspect",
        status: Status::Partial {
            gap: "Standard Iterator, Option and Result identity map closures, plus Result map_err closures, with side-effecting blocks. Supports empty resolved core panic calls, direct returns of the callback binding, shared borrows and shared Cell field mutation; Option and Result require MSRV 1.76. Custom or expanded macros, transformed returns, captured moves, nonidentity branches and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_is_ascii_check",
        status: Status::Partial {
            gap: "Character and byte ranges in contains and standard matches!, including nested assertions, alphabetic and hexadecimal unions, inferred closure parameter edits and MSRV checks. Arbitrary expansion and complex pattern forms remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_is_finite",
        status: Status::Partial {
            gap: "Compare one resolved float local with both inherent infinities, in either operand order. Constant aliases, computed infinities and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_is_infinite",
        status: Status::Partial {
            gap: "Match equality with both inherent infinities on the same resolved float local. Constant aliases, computed infinities and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_is_multiple_of",
        status: Status::Partial {
            gap: "Written remainder expressions compared with zero on unsigned primitive integers. Signed operands, nonzero comparison forms, custom operators, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_is_variant_and",
        status: Status::Partial {
            gap: "Written Boolean map chains with default extraction or literal Some or Ok comparisons, Option filter followed by is_some or is_none, stable local Option predicate disjunctions, and Result ok followed by is_some_and. Includes direct local declarative macro operands that expand to a Boolean Some or Ok. Other expansions, more complex receiver expressions and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_isolate_lowest_one",
        status: Status::Partial {
            gap: "Direct primitive integer parameter AND its wrapping_neg call. Unary negation, NonZero values, aliases and resolved method identity are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_let_else",
        status: Status::Partial {
            gap: "Identity branches including nested divergent conditions, match arms, discarded Result matches with diverging error blocks and selected unconditional never-typed statements before tails or loop exits. Placeholder rewrites, arbitrary control flow and pattern resolution remain incomplete",
        },
    },
    Lint {
        name: "clippy::manual_main_separator_str",
        status: Status::Partial {
            gap: "Directly written MAIN_SEPARATOR.to_string() references are checked. Aliases, non-reference contexts, MSRV and expanded expressions are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_map",
        status: Status::Partial {
            gap: "Direct Option matches and if let branches with selected reference, tuple and array patterns. Unit-returning methods respect option_map_unit_fn. Checks selected block tails, borrowed locals, nested matches and vec elements. Indirect captures, other expansions and some fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_memcpy",
        status: Status::Partial {
            gap: "Bounded written loops with contiguous indexed copies or standard Clone calls on slices, arrays and Vec. Includes offsets, fixed nested projections, multiple assignments and trailing unit-step local counters. Other counter updates, generated code, custom collection types and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_midpoint",
        status: Status::Partial {
            gap: "Written primitive additions with division by two, unsigned right shift by one, or float multiplication by one-half, with uint/float and signed integer MSRV boundaries and machine edits. Macro operands are retained when their types resolve, and comments between operands are preserved; macro-produced additions or factors, overloaded operators, and unresolved or mismatched types remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_next_back",
        status: Status::Partial {
            gap: "Adjacent standard Iterator rev and next calls. Other DoubleEndedIterator-producing expressions and custom adapters are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_non_exhaustive",
        status: Status::Partial {
            gap: "Written public structs with one nonpublic unit field and public enums with one unused hidden unit variant. Reexports, cross-file visibility and uses, generated declarations, aliases and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_noop_waker",
        status: Status::Partial {
            gap: "Direct standard Wake implementations with empty methods and local MSRV at least 1.85 when specified. Generated methods and inherited package versions remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_ok_err",
        status: Status::Partial {
            gap: "Direct match and if let projections from owned and borrowed Result values that preserve an Ok or Err payload in Some and discard the other variant as None. Coercions that change the payload, expanded patterns and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_ok_or",
        status: Status::Partial {
            gap: "Direct Option::map_or with standard Err fallback and standard Ok function or identity closure. map_or_else, match forms, aliases with unavailable identities and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_option_as_slice",
        status: Status::Partial {
            gap: "Direct Option as_ref conversions through two-branch matches, if-let, map_or, map_or_else and map with unwrap_or_default. Standard from_ref aliases, standard Default fallbacks, direct empty-slice forms and one literal-array zero-range shape are checked. Other empty-slice expressions, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_option_zip",
        status: Status::Partial {
            gap: "Builtin Option and_then and map with direct binding closures returning the two bindings as a tuple and a path map receiver. Other receiver expressions, operand evaluation effects, MSRV and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_pattern_char_comparison",
        status: Status::Partial {
            gap: "Direct standard string patterns with selected literal predicates and split or splitn equality against a named character. Complex expressions, general pattern arrays and generated closures remain incomplete",
        },
    },
    Lint {
        name: "clippy::manual_pop_if",
        status: Status::Partial {
            gap: "Written is_some_and, nested if let, let-chain, and map with false fallback on resolved Vec, VecDeque endpoints or feature-enabled BinaryHeap. Generated diagnostics, unresolved receivers, companion spans and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_range_contains",
        status: Status::Partial {
            gap: "Paired ordered integer comparisons and floating-point interval conjunctions outside constant contexts. Local MSRV attributes gate the check. Checks adjacent comparisons in logical chains and suggests contains for simple named integer intervals. Custom operators, expanded conditions, workspace MSRV and general fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_range_patterns",
        status: Status::Partial {
            gap: "Contiguous integer alternatives in written patterns, standard matches! calls and fixed patterns in invoked local macro arms. Generated fragments, nested wrappers, named constants, open ends and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_rem_euclid",
        status: Status::Partial {
            gap: "Written nested remainder and addition expressions with repeated nonzero integer literals. Named constants, local bindings, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_repeat_n",
        status: Status::Partial {
            gap: "Written standard repeat().take() with a direct std::iter::repeat or core::iter::repeat path, or an unaliased imported function. Worker evidence confirms standard repeat and Iterator::take. If or match contexts are skipped; aliases, package MSRV and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_retain",
        status: Status::Partial {
            gap: "Direct filter and collect self-assignments on resolved standard collections, including copied or cloned borrowed iterators and owned character filters. Checks written MSRV. Other adapters, complex places, method identity, configured MSRV and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_rotate",
        status: Status::Partial {
            gap: "Fixed-width integer rotations joined by OR or addition, with constant, subtraction or XOR shift pairs and edits. Supports direct field projection macros. General expansion and more complex operand equivalence remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_saturating_arithmetic",
        status: Status::Partial {
            gap: "Builtin checked integer add, subtract or multiply calls with sign-compatible boundary fallbacks, including written i128 and u128 decimal extrema and unsigned checked-sub defaults. Unresolved method or type evidence, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_slice_fill",
        status: Status::Partial {
            gap: "Complete zero-to-length loops and direct mutable iteration over standard arrays and slices. Typed literal and immutable Copy fills include written loop replacements. Other ranges, aliases, side effects, non-Copy fills, non-Clone elements and generated loops are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_slice_size_calculation",
        status: Status::Partial {
            gap: "Slice length times standard size_of with matching element types, including immutable bindings, nested references and unsized fields. Expanded operands, direct parameter fixes and general product rearrangement remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_split_once",
        status: Status::Partial {
            gap: "Standard str splitn or rsplitn with limit two and nth(1), skip(1).next() or two adjacent next bindings using matching unwrap or question mark. Tuple extraction, complex shadowing, project MSRV and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::manual_str_repeat",
        status: Status::Partial {
            gap: "Written standard repeat, take and collect chains with a String result and supported string operands or character literals. Generated chains, config and manifest MSRV, and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_strip",
        status: Status::Partial {
            gap: "Direct starts_with checks followed by same-receiver ASCII literal prefix slices of the matching byte length. Suffixes, escaped and non-ASCII patterns, aliases, mutation, multiple uses and generated code are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_swap",
        status: Status::Partial {
            gap: "Written swaps including selected standard vector indices and fields through mutable references. General borrow analysis, configured MSRV and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::manual_take",
        status: Status::Partial {
            gap: "A boolean condition cleared in its true branch with opposite literal results. Other types, complex branches, project MSRV, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_try_fold",
        status: Status::Partial {
            gap: "Direct standard Iterator fold with an initial standard Result, Option or ControlFlow value. General Try implementations, callback adjustment, MSRV and generated calls are unchecked",
        },
    },
    Lint {
        name: "clippy::manual_unwrap_or",
        status: Status::Partial {
            gap: "Option and Result match and if let edits with literal or checked integer fallbacks and local Result reuse checks. Complex constant expressions, expanded branches and indirect ownership remain partial",
        },
    },
    Lint {
        name: "clippy::manual_unwrap_or_default",
        status: Status::Partial {
            gap: "Direct Option and Result identity branches with literal, integer or standard collection defaults. Wildcard matches and if let support edits with move checks and selected inference guards. Explicit Some/None matches lack fixes. Other default equivalents, inference contexts and expansions remain partial",
        },
    },
    Lint {
        name: "clippy::manual_while_let_some",
        status: Status::Partial {
            gap: "A direct Vec-typed binding in a while !name.is_empty() loop whose first statement binds name.pop().unwrap() or expect(). Vec identity, VecDeque, arbitrary pop expressions, argument use, equivalent conditions, shadowing, macro expansion and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::many_single_char_names",
        status: Status::Partial {
            gap: "Default threshold in function bodies with written parameters, locals, nested blocks and match arms. Only the first binding span is reported. Custom thresholds, conditional scopes, ambiguous bare constant patterns, standalone constant bodies, generated bindings and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::map_all_any_identity",
        status: Status::Partial {
            gap: "Standard Iterator map followed directly by all or any with a simple identity. Record destructuring, binding chains, generated callbacks and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::map_clone",
        status: Status::Partial {
            gap: "Standard Iterator, Option and Result map with written copy or Clone callbacks. Some generic clone input types, overloaded deref, generated callbacks and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::map_collect_result_unit",
        status: Status::Partial {
            gap: "Written map followed directly by collect when worker evidence proves a standard Result with unit success type. Method resolution for map and collect, indirect chains and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::map_entry",
        status: Status::Partial {
            gap: "Direct standard map checks, conditional vacant insertions, simple HashMap else edits and diagnostics for reused non-Copy keys. Aliases, macro edits, complex captures and BTreeMap else branches remain partial",
        },
    },
    Lint {
        name: "clippy::map_err_ignore",
        status: Status::Partial {
            gap: "Wildcard closures passed directly to Result::map_err using method syntax, including println arguments. Qualified calls, generated callbacks, other macros and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::map_flatten",
        status: Status::Partial {
            gap: "Written adjacent standard Iterator, Option and Result map and flatten calls. Qualified syntax, mixed owners, generated chains and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::map_identity",
        status: Status::Partial {
            gap: "Resolved standard Iterator, Option and Result map calls with untyped callbacks that return input bindings or reconstruct tuples and slices. Standard Result::map_err also recognizes direct untyped closures returning their input error binding. Iterator maps also recognize records and tuple structs reconstructed from all direct bindings, including qualified constructors, reordered fields and explicit or shorthand record fields. Nested patterns, rest patterns, expansions, explicit callback types, turbofish identity callbacks and changes to iterator mutability are unchecked",
        },
    },
    Lint {
        name: "clippy::map_or_identity",
        status: Status::Partial {
            gap: "Standard Option and Result with a direct parameter-forwarding closure or core identity function. Destructuring, local aliases inside closures, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::map_unwrap_or",
        status: Status::Partial {
            gap: "Written Option and Result map calls followed by explicit fallbacks, with function-level minimum versions and local borrow checks. Written default fallbacks require a non-Boolean output and Rust 1.98. Caller expressions in standard formatting macros and complete default chains forwarded by local macros use exact source mappings. Other macro-owned chains, project-wide version handling for explicit fallbacks and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::map_with_unused_argument_over_ranges",
        status: Status::Partial {
            gap: "Written integer starts and selected dynamic upper bounds with wildcard or visibly unused names. Review edits cover direct lazy calls. Other expressions, expansion, eager edits and general capture analysis remain unchecked",
        },
    },
    Lint {
        name: "clippy::match_as_ref",
        status: Status::Partial {
            gap: "Two direct arms that forward a borrowed standard Option payload. Macro-generated arms are unchecked",
        },
    },
    Lint {
        name: "clippy::match_bool",
        status: Status::Partial {
            gap: "Two written literal or wildcard arms on a known boolean subject, including guards. Conditional arms, unresolved types, generated matches and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::match_like_matches_macro",
        status: Status::Partial {
            gap: "Literal boolean branches and supported guards. Expanded and conditional arms are unchecked",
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
        name: "clippy::match_result_ok",
        status: Status::Partial {
            gap: "Direct if and while let conditions using resolved Result::ok. Let chains and macros are unchecked",
        },
    },
    Lint {
        name: "clippy::match_same_arms",
        status: Status::Partial {
            gap: "Matches written in the source with textually equal bodies that declare no item. Intervening patterns must be disjoint by value. Integer bases, separators, suffixes and byte values are normalized. Negations and unresolved overlaps stay conservative",
        },
    },
    Lint {
        name: "clippy::match_single_binding",
        status: Status::Partial {
            gap: "One unguarded written arm with a wildcard, unit, simple binding, tuple or record pattern. Selected array length matches include let suggestions. Conditional arms, more complex nested patterns, expansion and other fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::match_str_case_mismatch",
        status: Status::Partial {
            gap: "Direct match arms with string literals and a standard string case conversion in the scrutinee. Pattern alternatives, nested wrappers beyond a written conversion call, generated matches and expansion are unchecked",
        },
    },
    Lint {
        name: "clippy::match_wildcard_for_single_variants",
        status: Status::Partial {
            gap: "Final unguarded catch-all for one remaining variant on resolved closed enums, excluding standard Option and Result. Nested exhaustiveness, generated or configured arms and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::mem_replace_option_with_none",
        status: Status::Partial {
            gap: "Direct resolved mem::replace calls with standard Option::None. Aliases and macro expansion depend on worker resolution, and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::mem_replace_option_with_some",
        status: Status::Partial {
            gap: "Direct standard mem::replace with Option::Some and a compatible written MSRV. Project configuration, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::mem_replace_with_default",
        status: Status::Partial {
            gap: "Direct standard mem::replace calls with standard Default methods, recognized standard empty collection constructors, zero-argument inherent constructors proven by a written Default body, written empty shared strings and slices, or standard empty vectors in direct values and flat default-valued tuples. Other default-equivalent expressions, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::mem_replace_with_uninit",
        status: Status::Partial {
            gap: "Standard mem::replace with uninitialized, assume_init on a new MaybeUninit, or selected zeroed aggregate values. Complex initialization paths, full validity and expansion are unchecked",
        },
    },
    Lint {
        name: "clippy::min_ident_chars",
        status: Status::Partial {
            gap: "Written names, explicit use aliases and resolved bindings, with configured threshold and allowlist. Direct trait implementation names and positional parameters use resolved declaration evidence. Destructured trait signatures, generated names and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::min_max",
        status: Status::Partial {
            gap: "Opposed standard min and max methods and free calls with integer or string bounds, plus primitive float method chains. Complex constants, expanded calls and other ordered types remain unchecked",
        },
    },
    Lint {
        name: "clippy::mismatched_bit_width_type",
        status: Status::Partial {
            gap: "Written BITS subtraction from leading_zeros on primitive and standard NonZero integers, including resolved aliases. Honors the Rust 1.97 minimum. Generated code and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::misnamed_getters",
        status: Status::Partial {
            gap: "Single-expression self field accessors with matching written local record field types, including one same-file explicitly qualified core::ops::Deref or std::ops::Deref layer with a unique non-generic target. Aliases, longer chains, conditional or ambiguous declarations and expanded accessors remain unchecked",
        },
    },
    Lint {
        name: "clippy::misrefactored_assign_op",
        status: Status::Partial {
            gap: "Written compound assignments with equivalent stable places. Computed index equivalence and expansions are unchecked",
        },
    },
    Lint {
        name: "clippy::missing_asserts_for_indexing",
        status: Status::Partial {
            gap: "Insufficient length assertions before repeated literal indexes or ranges on borrowed slice parameters. Missing assertions, computed indexes, fields and complex control flow remain unchecked",
        },
    },
    Lint {
        name: "clippy::missing_const_for_fn",
        status: Status::Partial {
            gap: "Selected literal and identity free functions, in-bounds literal indexing of Copy array parameters since Rust 1.61, integer parameter tails with literal addition, subtraction or multiplication, single literal additions and subtractions through mutable integer references since Rust 1.83, empty C and system ABI functions including unwind variants, resolved empty String returns and inline or locally moved empty Vec fields since Rust 1.46, inherent Self record constructors using integers, None or a directly moved parameter, and selected shared methods returning borrowed const-length arrays. Other ABIs, general calls, complex bounds, macro expansions and full const evaluation remain unchecked",
        },
    },
    Lint {
        name: "clippy::missing_const_for_thread_local",
        status: Status::Partial {
            gap: "Direct literal initializers in a standard thread_local macro call. Const blocks, nonliteral constant expressions, function calls, attributes, conditional initialization and macro expansion parity remain unchecked",
        },
    },
    Lint {
        name: "clippy::missing_enforced_import_renames",
        status: Status::Partial {
            gap: "Direct resolved single imports configured with an exact path and required alias. Nested import shapes, glob imports, macro expansions and changed configuration replay remain unchecked",
        },
    },
    Lint {
        name: "clippy::missing_errors_doc",
        status: Status::Partial {
            gap: "Exported written functions with a resolved standard Result return type, including async signatures and aliases. Opaque future outputs, complex Markdown and generated or conditional documentation are unchecked",
        },
    },
    Lint {
        name: "clippy::missing_panics_doc",
        status: Status::Partial {
            gap: "Exported written functions with a direct standard panic or assert macro or an Option or Result extraction outside always-const contexts. Indirect calls, renamed macros, complex Markdown and generated documentation are unchecked",
        },
    },
    Lint {
        name: "clippy::missing_safety_doc",
        status: Status::Partial {
            gap: "Written unsafe traits and fields, plus exported unsafe functions and trait or inherent methods. Nondefault private-item settings, generated items and complex Markdown or conditional docs are unchecked",
        },
    },
    Lint {
        name: "clippy::missing_spin_loop",
        status: Status::Partial {
            gap: "Empty while bodies around load or compare-exchange calls when a fully qualified standard AtomicBool or AtomicUsize type is written in the function. Type aliases, other atomics, imported paths, expression normalization, custom shadowing and no_std core selection remain unchecked",
        },
    },
    Lint {
        name: "clippy::missing_transmute_annotations",
        status: Status::Partial {
            gap: "Written standard transmute calls with resolved source and target types. Renamed functions, macros, unresolved layouts and fixes remain unchecked",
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
        name: "clippy::module_name_repetitions",
        status: Status::Partial {
            gap: "Written public children and simple reexports of public inline modules. External module files, grouped imports and non-default configuration are unchecked",
        },
    },
    Lint {
        name: "clippy::modulo_arithmetic",
        status: Status::Partial {
            gap: "Signed integer and stable floating remainder operations including assignments, with width-specific signs for decimal literals, sums and differences. Also checks runtime f16 and f128 path operands. Extended-width constant evaluation, other floating constant forms, expanded syntax and exact constant messages remain unchecked",
        },
    },
    Lint {
        name: "clippy::modulo_one",
        status: Status::Partial {
            gap: "Primitive integer remainder with a literal one, an unsigned constant one or a signed constant negative one. Casts, bitwise complement, unresolved constants, borrowed divisors, overloaded operators, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::multi_assignments",
        status: Status::Partial {
            gap: "Written plain assignments, including single-expression blocks and parentheses. Generated assignments and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::multiple_bound_locations",
        status: Status::Partial {
            gap: "Inline type and lifetime bounds repeated on a plain subject in the same function where clause. Additional locations and macro output are excluded",
        },
    },
    Lint {
        name: "clippy::multiple_unsafe_ops_per_block",
        status: Status::Partial {
            gap: "Written unsafe blocks with resolved unsafe operations counted by rust-analyzer HIR, including direct calls, unsafe function pointers, raw pointer dereferences, mutable static access and awaited unsafe calls. Unresolved HIR is reported as a coverage gap. Raw addresses of plain struct fields count an explicit raw pointer dereference or mutable static base once. Standard asm with a single literal and caller-written calls in selected formatting, assertion and forwarding macros are counted by source range. Same-file declarative templates count once per written invocation. Raw addresses of local union fields distinguish plain projections from explicit dereferences and adjusted reference reads. External macros, assembly operands and more complex projections remain incomplete",
        },
    },
    Lint {
        name: "clippy::must_use_candidate",
        status: Status::Partial {
            gap: "Public functions and inherent methods reachable from the crate root. Macro output is missed; a parameter that could be changed or a mutable static silences",
        },
    },
    Lint {
        name: "clippy::must_use_unit",
        status: Status::Partial {
            gap: "Direct must-use attributes and bare must_use inside cfg_attr(all(), ...) on functions with omitted, unit or never returns. Other cfg predicates, generated attributes and suggestions remain incomplete",
        },
    },
    Lint {
        name: "clippy::mut_from_ref",
        status: Status::Partial {
            gap: "Shared reference inputs tied to mutable returns by named lifetimes, elided shared receivers or a single input reference. Includes unsafe functions, written unsafe blocks and trait declarations. Nested lifetime relationships, typed receivers and macro expansions are incomplete",
        },
    },
    Lint {
        name: "clippy::mut_mut",
        status: Status::Partial {
            gap: "Written consecutive mutable borrow expressions and mutable reference types, with MaybeIncorrect prefix edits when removal preserves comments. Inferred mutable reborrows, macro expansions, raw pointers and shared-reference breaks are unchecked",
        },
    },
    Lint {
        name: "clippy::mut_mutex_lock",
        status: Status::Partial {
            gap: "Direct standard Mutex::lock calls on an explicit mutable reference with worker-proven Mutex receiver type. Reborrow adjustments, custom Deref, aliases and macro-generated calls remain unchecked",
        },
    },
    Lint {
        name: "clippy::mut_range_bound",
        status: Status::Partial {
            gap: "Direct assignment operators to a written mutable name used as a for-range endpoint in the same function. Binding identity, nested scope shadowing, mutable borrows, method mutation, destructuring, macro expansion and alternate range forms remain unchecked",
        },
    },
    Lint {
        name: "clippy::mutable_key_type",
        status: Status::Partial {
            gap: "Top-level standard map or set types in signatures, annotations and inferred constructor calls whose written key contains a resolved standard Cell, RefCell or atomic type. References are included and pointer keys are skipped. Direct fields of local nongeneric structs are checked, including tuple elements. Nested wrappers and macro expansion remain incomplete",
        },
    },
    Lint {
        name: "named_arguments_used_positionally",
        status: Status::Partial {
            gap: "Written named operands in resolved standard println, print, format and format_args literal templates with one implicit or explicit positional value use. Repeated positional uses, dynamic width and precision, invalid calls, generated templates and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_arbitrary_self_type",
        status: Status::Partial {
            gap: "Written direct Self and single shared or mutable reference receivers. Wrapped or generated receivers and fixes are excluded",
        },
    },
    Lint {
        name: "clippy::needless_as_bytes",
        status: Status::Partial {
            gap: "Written as_bytes and bytes followed by standard len or is_empty on str and String, including exact written expressions in standard println! arguments. The receiver check includes trait methods on String. Other macros, arbitrary deref wrappers and fixes are unchecked",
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
            gap: "Direct boolean literal branches and trailing guards over bare bools or opposite bool literals wrapped by the same resolved tuple struct or tuple enum variant. Resolved ordinary functions, different constructor IDs, equal values, annotated results, adjacent earlier guards and comments over the candidate span are excluded. Generated forms, fixes and non-tail control flow are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_bool_assign",
        status: Status::Partial {
            gap: "Opposite Boolean assignments to one local or its direct dereference in single-statement if branches. Other projections, equal literals, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_borrow",
        status: Status::Partial {
            gap: "Written call arguments, reference-typed let initializers, direct match arms in those contexts, shared tuple fields in typed lets, declared tuple parameters and Option::unwrap_or, shared borrows in inferred matches with an independent reference arm (including block tails and single unlabelled loop exits), field and callable-field access, and method receivers with proven built-in reference adjustments. Mutable field reborrows on Copy union members distinguish block copies from direct ManuallyDrop places. Shared ref bindings with resolved uses support grouped edits, including or-patterns and mapped local macro inputs. Shared trait methods on path receivers require preserved method selection. General expansion, other union projections, overloaded deref and other fixes remain partial",
        },
    },
    Lint {
        name: "clippy::needless_borrowed_reference",
        status: Status::Partial {
            gap: "Written shared patterns with explicit shared bindings and optional wildcards. Or patterns and expanded patterns are skipped",
        },
    },
    Lint {
        name: "clippy::needless_borrows_for_generic_args",
        status: Status::Partial {
            gap: "Selected Copy bounds, Command::args arrays, standard String temporaries at resolved AsRef calls and shared borrows of string literals in Path::join. General call inference, custom traits and macro expansion remain incomplete",
        },
    },
    Lint {
        name: "clippy::needless_character_iteration",
        status: Status::Partial {
            gap: "Direct chars all and any ASCII checks with simple closure bodies or one immutable alias. Binding chains, arbitrary predicates, extra effects, other adapters and generated closures remain unchecked",
        },
    },
    Lint {
        name: "clippy::needless_collect",
        status: Status::Partial {
            gap: "Immediate written length, emptiness, membership and scalar index on supported standard collections with typed iterator evidence. Immediate emptiness and membership queries include edits and support wrappers dereferencing to Vec. Direct collect arguments to selected IntoIterator parameters include removal edits. Single-use collection bindings include two-part suggestions for adjacent queries, selected loop header lengths and same-iteration membership after a sibling collection. Adjacent pushes and extends before iteration include review edits. Native mode reverses successive front pushes to preserve order. Clippy mode retains the pinned suggestion in source order. Other nonadjacent uses, other generic obligations, other custom collections, expansions and other fixes remain unchecked",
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
        name: "clippy::needless_ifs",
        status: Status::Partial {
            gap: "Direct empty if bodies without else, excluding let conditions and blocks with comments. Expansion context and exact compiler side-effect classification remain unchecked",
        },
    },
    Lint {
        name: "clippy::needless_late_init",
        status: Status::Partial {
            gap: "Direct assignments and parallel assignment suffixes across complete written branches with ordered drop checks for intervening declarations. General name resolution, divergence, macro expansions, secondary locations and fixes remain partial",
        },
    },
    Lint {
        name: "clippy::needless_lifetimes",
        status: Status::Partial {
            gap: "Independent named lifetimes on direct input references and nested output references in written signatures, including unrelated where clauses and independent callable bounds in inputs and outputs. Single borrowed dyn trait paths require a resolved trait without lifetime parameters. Supports Box<Self> by value and references to Arc<Self> or Rc<Self> with method-local clippy::msrv of 1.81 or later. One independent lifetime used in the direct borrowed self type of a trait impl is reported with paired deletions. Other typed receivers, macros, other opaque return types, explicit lifetime coupling, ambiguous multiple-input outputs and other fixes are excluded",
        },
    },
    Lint {
        name: "clippy::needless_match",
        status: Status::Partial {
            gap: "Written identity matches and if-let chains including simple path guards and bound variants. Complex guards, generated expressions and general fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::needless_maybe_sized",
        status: Status::Partial {
            gap: "Standard Sized requirements and unambiguous attribute-free same-file supertraits for type parameters and argument-position impl Trait. Other imported or qualified supertraits, macro output, associated type bounds and fixes are excluded",
        },
    },
    Lint {
        name: "clippy::needless_nonzero_get",
        status: Status::Partial {
            gap: "Direct standard NonZero get calls immediately used by same-result integer methods. Unsigned division and remainder operators include MSRV checks and comment-aware removal edits. Method fixes, trait collisions and expanded expressions remain unchecked",
        },
    },
    Lint {
        name: "clippy::needless_option_as_deref",
        status: Status::Partial {
            gap: "Resolved builtin Option as_deref and as_deref_mut calls whose written receiver and result both resolve to Option. Receiver lifetime uses, aliases, macro expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_option_take",
        status: Status::Partial {
            gap: "Resolved builtin Option::take calls whose receiver is a direct call or method-call temporary. Other temporary expression forms, aliases, macro expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_parens_on_range_literals",
        status: Status::Partial {
            gap: "Parenthesized written range expression literals, excluding unsuffixed float starts and unary negation. Expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_pass_by_ref_mut",
        status: Status::Partial {
            gap: "Private synchronous safe free functions and inherent methods with directly named mutable references are checked when their resolved parameter has no body uses, including safe function-pointer parameter types. Standard Vec references also check shared receiver methods and direct forwarding to shared Vec-reference parameters. Private async i32 references with a single standard debug print statement support mut removal. Unused mutable i32 and u32 references in private async functions with one directly awaited mutation block also support removal. Empty private inherent methods and private async methods with a single directly awaited increment block support unused mutable receivers and unused mutable i32 or u32 arguments in the async block. Other used non-Vec parameters, outer unsafe or foreign-ABI functions, unsafe blocks, mutation and alias analysis, unresolved or macro-hidden uses, function-item uses, closures, other async code, trait methods, other receiver uses and other fixes remain unchecked",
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
        name: "clippy::unnecessary_box_returns",
        status: Status::Partial {
            gap: "Written standard Box return types with known small payloads. Complex aliases, configured thresholds and indirect exports remain incomplete",
        },
    },
    Lint {
        name: "clippy::ref_binding_to_reference",
        status: Status::Partial {
            gap: "Written shared ref bindings in parameters and match arms. Complex patterns and general macro expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::large_types_passed_by_value",
        status: Status::Partial {
            gap: "Immutable written Copy arguments with known layouts above the default 256-byte limit. Custom limits, indirect exports and general expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::match_wild_err_arm",
        status: Status::Partial {
            gap: "Unqualified Err patterns with wildcards or unused underscore bindings and a direct panic macro. General macro wrappers and generated matches remain incomplete",
        },
    },
    Lint {
        name: "clippy::pathbuf_init_then_push",
        status: Status::Partial {
            gap: "Adjacent written PathBuf bindings or assignments and push statements. Complex destructuring and generated statements remain incomplete",
        },
    },
    Lint {
        name: "clippy::fallible_impl_from",
        status: Status::Partial {
            gap: "Written From implementations with direct panic or Option and Result unwrap calls. Generated implementations, macro wrappers and secondary notes remain incomplete",
        },
    },
    Lint {
        name: "clippy::maybe_infinite_iter",
        status: Status::Partial {
            gap: "Short circuit consumers, scan and take_while over written standard unbounded sources. General expansions and custom iterator bodies remain incomplete",
        },
    },
    Lint {
        name: "clippy::cast_ptr_alignment",
        status: Status::Partial {
            gap: "Explicit raw pointer casts with known layouts. General expansions and cfg-dependent aliases remain incomplete",
        },
    },
    Lint {
        name: "clippy::iter_not_returning_iterator",
        status: Status::Partial {
            gap: "Written iter and iter_mut signatures with resolved types. General expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::return_self_not_must_use",
        status: Status::Partial {
            gap: "Public methods returning Self. Type aliases, indirect exports and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::naive_bytecount",
        status: Status::Partial {
            gap: "Written slice byte equality counts. Complex bindings and generated chains remain incomplete",
        },
    },
    Lint {
        name: "clippy::format_collect",
        status: Status::Partial {
            gap: "Direct format macro tails in map closures collecting into String. Wrapper macros and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::ref_patterns",
        status: Status::Partial {
            gap: "Written immutable ref bindings outside derived implementations. Expansion provenance remains incomplete",
        },
    },
    Lint {
        name: "clippy::flat_map_option",
        status: Status::Partial {
            gap: "Written flat_map with standard Option outputs. Generated calls and unresolved callables remain incomplete",
        },
    },
    Lint {
        name: "clippy::unnecessary_join",
        status: Status::Partial {
            gap: "Written collect and empty literal join chains. Computed separators and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::path_buf_push_overwrite",
        status: Status::Partial {
            gap: "Written rooted Unix path literals. Windows paths and macro arguments remain incomplete",
        },
    },
    Lint {
        name: "clippy::verbose_file_reads",
        status: Status::Partial {
            gap: "Direct path receivers for File reads. Expansions and indirect expressions remain incomplete",
        },
    },
    Lint {
        name: "clippy::use_debug",
        status: Status::Partial {
            gap: "Written debug placeholders in print and write macros. Computed templates and wrappers remain incomplete",
        },
    },
    Lint {
        name: "clippy::same_length_and_capacity",
        status: Status::Partial {
            gap: "Written Vec and String constructors with matching simple values. General equivalence and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::single_option_map",
        status: Status::Partial {
            gap: "Written parameter mappings. Generated functions and complex patterns remain incomplete",
        },
    },
    Lint {
        name: "clippy::coerce_container_to_any",
        status: Status::Partial {
            gap: "Direct borrows and local references only. Custom dereference chains and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::mixed_read_write_in_expression",
        status: Status::Partial {
            gap: "Written sibling reads and block assignments. General control flow and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::significant_drop_in_scrutinee",
        status: Status::Partial {
            gap: "Standard guard temporaries in selected match methods, field assignments, returned guard fields and awaited scalar dereferences. Direct if let first().copied() and while let pop() on integers. Custom guards, chains and other control flow remain incomplete",
        },
    },
    Lint {
        name: "clippy::uninhabited_references",
        status: Status::Partial {
            gap: "Written references and dereferences involving empty enums. Macro expansions and composite types remain incomplete",
        },
    },
    Lint {
        name: "clippy::implicit_hasher",
        status: Status::Partial {
            gap: "Written top-level function inputs and public trait implementations for standard maps and sets, including singleton tuples. Re-exports, generated forms and complex constructors remain incomplete",
        },
    },
    Lint {
        name: "clippy::missing_fields_in_debug",
        status: Status::Partial {
            gap: "Manual named struct builders. Macros, tuple structs and indirect accesses remain incomplete",
        },
    },
    Lint {
        name: "clippy::significant_drop_tightening",
        status: Status::Partial {
            gap: "Written local mutex guards with direct method uses or copied dereferences. Other guards and control flow remain incomplete",
        },
    },
    Lint {
        name: "clippy::transmute_undefined_repr",
        status: Status::Partial {
            gap: "Concrete pairs with references and single-field wrappers. Raw pointers and generic layouts remain incomplete",
        },
    },
    Lint {
        name: "clippy::useless_let_if_seq",
        status: Status::Partial {
            gap: "Adjacent local declarations and conditional assignments with numeric evidence. Other types, indirect assignments and general macro expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::needless_range_loop",
        status: Status::Partial {
            gap: "Written zero-to-length loops and bounded loops that directly index one resolved array, slice or Vec, including standard formatting calls and a separately printed index. Full read-only ranges over named constant, static and tuple-field arrays support two-part placeholder suggestions. Recognized direct copies stay quiet. General expansions, other uses of the index and fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::needless_raw_string_hashes",
        status: Status::Partial {
            gap: "Written raw strings, byte strings and C strings with excess delimiter hashes at default settings, including simple arguments to resolved standard formatting macros. Machine-applicable paired deletions for written literals. Other macro inputs, expansions, custom hash settings and macro suggestions are unchecked",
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
        name: "clippy::needless_return_with_question_mark",
        status: Status::Partial {
            gap: "Non-final direct return statements whose question-mark operand calls the standard Result::Err constructor. Never-type coercions, nested control flow and expansion remain unchecked",
        },
    },
    Lint {
        name: "clippy::needless_splitn",
        status: Status::Partial {
            gap: "Literal standard str splitn or rsplitn limits followed directly by next or nth with a literal index. Other iterator consumption, indirect bindings, constant expressions, MSRV and expansion are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_type_cast",
        status: Status::Partial {
            gap: "Explicit integer locals cast to one target. Covers literals, simple literal sums and repeated casts of selected call, method and constant initializers. Pointer casts, other initializers and macro expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::needless_update",
        status: Status::Partial {
            gap: "Written exhaustive struct updates with all fields resolved, including aliases and shorthand. Generated declarations, conditional fields, changed-only propagation from other files and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::neg_cmp_op_on_partial_ord",
        status: Status::Partial {
            gap: "Negated written ordering comparison on an explicitly typed f32 or f64 parameter. Custom PartialOrd implementations, aliases, expanded comparisons and other partial-order types are unchecked",
        },
    },
    Lint {
        name: "clippy::neg_multiply",
        status: Status::Partial {
            gap: "Written multiplication of primitive integers and floats by a negative unit literal. Reference operands, constant expressions, macros and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::never_loop",
        status: Status::Partial {
            gap: "Written loops with explicit transfers, typed diverging calls, selected macro expansions and diverging Iterator::for_each closures. Complex label flow, opaque macros, other reductions and general multipart loop rewrites remain partial",
        },
    },
    Lint {
        name: "clippy::new_ret_no_self",
        status: Status::Partial {
            gap: "Written new methods including local opaque trait bounds with primitive arguments or associated type equalities. Qualified types, return aliases and general opaque type resolution remain incomplete",
        },
    },
    Lint {
        name: "clippy::new_without_default",
        status: Status::Partial {
            gap: "Safe zero-argument constructors returning the implementing type require worker-confirmed reachability. Direct re-exports of types from file modules are checked. Cross-file defaults, hidden inline modules, generated declarations and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::no_effect",
        status: Status::Partial {
            gap: "Written scalar and aggregate expressions with literal operands, including local primitive union literals. General constructors, paths, drop behavior, overloaded operators, macros and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::no_effect_replace",
        status: Status::Partial {
            gap: "Direct replace and replacen on standard string receivers with identical written arguments or equivalent decoded character and string literals. General expression equivalence, macro expansion and constant folding remain unchecked",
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
        name: "clippy::non_canonical_clone_impl",
        status: Status::Partial {
            gap: "Written Clone methods on types proven Copy in their impl environment, with review-required deletion of explicit clone_from methods. Generated methods and clone body fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::non_canonical_partial_ord_impl",
        status: Status::Partial {
            gap: "Written same-type PartialOrd implementations on types proven Ord. Body replacements require a simple named parameter and unambiguous standard Ord cmp. Generated methods, ambiguous dispatch and complex parameter fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::non_minimal_cfg",
        status: Status::Partial {
            gap: "Written singleton all and any, and empty all, reached through all and any in cfg predicates, even on inactive inline items. Negations, cfg_attr and macro predicates, inactive external files and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::non_octal_unix_permissions",
        status: Status::Partial {
            gap: "The check exempts octal and binary literals and verifies the Unix extension trait and filesystem type. Aliased constructor names and non-Unix platform APIs are outside this check. Generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::nonminimal_bool",
        status: Status::Partial {
            gap: "Written primitive negations, integer cast comparisons, identities, selected De Morgan chains and repeated terms. Resolved standard predicates support direct invertible closures and simple assertion conditions. Negated predicate pairs on simple paths distinguish standard inversion from custom negation. General minimization, expansions and overloaded operators remain incomplete",
        },
    },
    Lint {
        name: "clippy::nonnull_unchecked_on_box_ptr",
        status: Status::Partial {
            gap: "Direct written nested calls resolved to standard NonNull::new_unchecked and Box::into_raw, including aliases, reporting the unsafe keyword for an enclosing empty unsafe block. Selected local identity macro wrappers support whole-block replacements. General generated calls, intervening calls, package MSRV and other suggestions remain incomplete",
        },
    },
    Lint {
        name: "clippy::nonsensical_open_options",
        status: Status::Partial {
            gap: "Repeated settings and conflicting read, append, and truncate flags are checked on a direct constructor chain. Tokio builders and trait extension chains are outside this check. Generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::nonstandard_macro_braces",
        status: Status::Partial {
            gap: "Written calls to selected standard macros using a nonconventional delimiter. Custom configured macro names and calls written inside macro definitions remain unchecked",
        },
    },
    Lint {
        name: "clippy::not_unsafe_ptr_arg_deref",
        status: Status::Partial {
            gap: "Direct unary dereferences, as_ref or as_mut methods, and fully qualified ptr::read or read_unaligned calls on named raw pointer parameters in public safe functions. Includes selected println arguments and public trait implementations. Complex aliases, other unsafe operations, re-exports, generated bodies and other targets are unchecked",
        },
    },
    Lint {
        name: "clippy::obfuscated_if_else",
        status: Status::Partial {
            gap: "Direct Boolean literals, comparisons, named values or explicit dereferences using builtin bool::then or bool::then_some, ending in builtin Option unwrap_or, unwrap_or_else, or unwrap_or_default. Split chains, macro expansions, other receiver expressions, non-closure then arguments, unsupported unwrap_or_else fallbacks, and fixes are unchecked",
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
        name: "clippy::only_used_in_recursion",
        status: Status::Partial {
            gap: "Simple named parameters appearing once as unchanged arguments to direct same-name calls. Function identity, parameter-to-argument dependency propagation, shadowing, method recursion, side effects, closures, macros and generated code remain unchecked",
        },
    },
    Lint {
        name: "clippy::op_ref",
        status: Status::Partial {
            gap: "Both shared references to integer literals, plus one right shared borrow on written addition, multiplication and bitwise and when the referent is Copy and the resolved standard operator accepts the unborrowed value. Matching recursive operator implementations are suppressed. Left borrows, both arbitrary borrowed operands, comparisons, other operators, macro-expanded operands and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::option_as_ref_deref",
        status: Status::Partial {
            gap: "Written Option as_ref and as_mut mappings with standard dereference paths, method closures or double borrows at Rust 1.40 and later. Generated expressions and unresolved receiver adjustments remain unchecked",
        },
    },
    Lint {
        name: "clippy::option_env_unwrap",
        status: Status::Partial {
            gap: "Direct unqualified option_env calls followed by unwrap or expect and single expressions forwarded by local declarative macros. Procedural expansions, nested forwarding and help text remain incomplete",
        },
    },
    Lint {
        name: "clippy::option_filter_map",
        status: Status::Partial {
            gap: "Standard Option or Iterator filter and map chains with direct Option predicates and extraction. Generated operations and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::option_if_let_else",
        status: Status::Partial {
            gap: "Simple Option branches including borrowed and mutable bindings, direct function calls on shared and mutable Option match bindings and selected lazy local closure or self-contained arithmetic block fallbacks, plus selected Result branches with Ok arithmetic or owned byte slices and empty Vec fallbacks, and Result matches cloning owned Strings with String::new() fallbacks. General captures, other nonliteral Result fallbacks and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::option_map_or_none",
        status: Status::Partial {
            gap: "Standard Option map_or with a resolved None fallback. Macro-generated fallbacks and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::option_map_unit_fn",
        status: Status::Partial {
            gap: "Discarded standard Option::map calls with unit closures, unit or diverging function items and selected diverging closures. Expanded code, complex callbacks and fixes for ordinary unit closures remain unchecked",
        },
    },
    Lint {
        name: "clippy::option_option",
        status: Status::Partial {
            gap: "Direct nested Option types in signatures and fields, with same-file renamed imports. Type alias bodies, locals, trait implementations, generated types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::option_zip_none",
        status: Status::Partial {
            gap: "Standard Option zip method and associated calls with a directly written None operand. Expanded and inferred empty operands and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::or_fun_call",
        status: Status::Partial {
            gap: "Selected standard Option and Result fallback calls, with literal to_string().len() cast to i32 in map_or, including Option unwrap_or and map_or with eager calls in ordinary blocks and sums, plus unwrap_or indexing standard maps. Option unwrap_or supports a delayed to_string call on a literal and a single call with an argument in an unsafe block. General constant evaluation, entry APIs, other indexing, outer method chains, macros and other nested expressions remain incomplete",
        },
    },
    Lint {
        name: "clippy::or_then_unwrap",
        status: Status::Partial {
            gap: "Standard Option and Result or and unwrap chains with a directly written successful constructor. Generated constructors and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::out_of_bounds_indexing",
        status: Status::Partial {
            gap: "Known-length arrays, including references, direct integer constants and range endpoints. The const exemption applies independently of test settings. Unknown lengths, runtime bounds, slices and Vec, custom Index implementations, generated access and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::overly_complex_bool_expr",
        status: Status::Partial {
            gap: "Written short-circuit expressions with up to five primitive atoms and an irrelevant input. Calls, assignments, generated operands, larger formulas and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::owned_cow",
        status: Status::Partial {
            gap: "Function parameter types using an imported standard Cow with owned String. Cow identity through aliases, Vec, PathBuf, OsString, other type positions and macro expansion are not checked",
        },
    },
    Lint {
        name: "clippy::panic",
        status: Status::Partial {
            gap: "Direct panic macros including callable const functions and standard panic_any path calls including same-file import aliases. Test builds distinguish ordinary root code from test functions and inline cfg(test) scopes. External modules retain a broad exemption. Compound cfg, indirect calls, cross-file aliases and generated calls are unchecked",
        },
    },
    Lint {
        name: "clippy::panicking_overflow_checks",
        status: Status::Partial {
            gap: "Written unsigned addition or subtraction comparisons against a repeated simple place. Arbitrary repeated expressions, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::panicking_unwrap",
        status: Status::Partial {
            gap: "Written unwrap, unwrap_err and expect on locals in variant-test branches, including direct standard print and format arguments with immutable Option or Result locals. Implied conjunctions, disjunctions, negation, standard reference adapters and direct Option field unwraps support disjoint sibling writes. Indirect projections, nested expansions, ambiguous mutations and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::partialeq_ne_impl",
        status: Status::Partial {
            gap: "Written ne overrides using the prelude name without visible shadowing or explicit core or std paths. Imported aliases, cross-file shadowing, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::partialeq_to_none",
        status: Status::Partial {
            gap: "Selected direct and referenced None comparisons with standard Option evidence. Qualified paths, custom dereference and complex fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::equatable_if_let",
        status: Status::Partial {
            gap: "Written single-value let patterns with resolved equality, nested reference adjustments and const contexts. Macro expansions, ambiguous names and unavailable type evidence remain incomplete",
        },
    },
    Lint {
        name: "clippy::pattern_type_mismatch",
        status: Status::Partial {
            gap: "The first implicit shared or mutable reference adjustment in written match arms, if or while let, initialized let, and function or closure parameter patterns, including nested constructors and alternatives. For-loop desugaring, macro patterns, unavailable type evidence, explicit dereferences without another adjustment and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unimplemented",
        status: Status::Partial {
            gap: "Direct standard calls including qualified names and selected aliases. Generated invocations remain incomplete",
        },
    },
    Lint {
        name: "clippy::unnecessary_struct_initialization",
        status: Status::Partial {
            gap: "Written local record reconstruction from one source, copied self, selected boxed record temporaries and half-open ranges rebuilt from one owned standard range. Other dereferences, range kinds and macros remain incomplete",
        },
    },
    Lint {
        name: "clippy::unreachable",
        status: Status::Partial {
            gap: "Direct standard calls including qualified names and selected aliases. Generated invocations remain incomplete",
        },
    },
    Lint {
        name: "clippy::single_call_fn",
        status: Status::Partial {
            gap: "Written private functions and selected associated functions with one resolved path use. Method dispatch, macro origins, exported API overrides and use-site notes remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_semicolon",
        status: Status::Partial {
            gap: "Written unit if and match statements with removable semicolons. Postfix match, expanded syntax and pre-2024 temporary lifetime analysis remain incomplete",
        },
    },
    Lint {
        name: "clippy::disallowed_script_idents",
        status: Status::Partial {
            gap: "Written identifiers under the default Latin policy. Custom allowed scripts, cross-file deduplication and expansion origins remain unchecked",
        },
    },
    Lint {
        name: "clippy::with_capacity_zero",
        status: Status::Partial {
            gap: "Resolved standard constructors with literal zero. Comments, constants and expanded calls remain incomplete",
        },
    },
    Lint {
        name: "clippy::unused_peekable",
        status: Status::Partial {
            gap: "Simple standard Peekable bindings and local uses. Complex patterns, escapes and generated bindings remain incomplete",
        },
    },
    Lint {
        name: "clippy::unused_result_ok",
        status: Status::Partial {
            gap: "Direct Result receivers in written semicolon statements. Macro statements and macro receivers remain incomplete",
        },
    },
    Lint {
        name: "clippy::unused_rounding",
        status: Status::Partial {
            gap: "Written whole float literals with ceil, floor or round. Macro expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::unwrap_in_result",
        status: Status::Partial {
            gap: "Written unwrap and expect calls in matching Option or Result functions. Expansion, complex body boundaries and supplementary notes remain incomplete",
        },
    },
    Lint {
        name: "clippy::used_underscore_items",
        status: Status::Partial {
            gap: "Written uses of local underscore-prefixed functions, constants, statics, constructors, variants and methods. Generated references, external definitions and definition-level attributes remain incomplete",
        },
    },
    Lint {
        name: "clippy::no_effect_underscore_binding",
        status: Status::Partial {
            gap: "Unused simple underscore bindings with selected literal, closure, record and array index initializers. General effects, destructuring and expanded code remain incomplete",
        },
    },
    Lint {
        name: "clippy::rest_pat_in_fully_bound_structs",
        status: Status::Partial {
            gap: "Fully listed written exhaustive struct patterns, with removal of the rest token. Generated patterns, unions and unresolved type paths remain incomplete",
        },
    },
    Lint {
        name: "clippy::rest_pattern_accessible_field",
        status: Status::Partial {
            gap: "Written record patterns and direct destructuring assignments. Visible fields follow declaration order and required rest tokens stay in place. Expanded patterns and unresolved definitions remain incomplete",
        },
    },
    Lint {
        name: "clippy::unnecessary_rest_pattern",
        status: Status::Partial {
            gap: "Written local record patterns with no fields left to match, including empty variants and unit aliases. External definitions and expanded patterns remain incomplete",
        },
    },
    Lint {
        name: "clippy::used_underscore_binding",
        status: Status::Partial {
            gap: "Resolved written local and parameter path reads with one leading underscore are checked using Clippy's field projection and assignment rules. Written field accesses on local structs are checked except PhantomData. Items, macro or derived expansions, unresolved paths, unavailable adjustments and broader borrow or alias analysis remain unchecked",
        },
    },
    Lint {
        name: "clippy::path_ends_with_ext",
        status: Status::Partial {
            gap: "Standard Path::ends_with with a short alphanumeric dot suffix is checked. Dotfile allowlist, computed arguments, configuration and expanded calls are unchecked",
        },
    },
    Lint {
        name: "clippy::permissions_set_readonly_false",
        status: Status::Partial {
            gap: "The argument must be literal false and the original receiver must be standard Permissions. Macro-generated calls are outside this check. Generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::pointers_in_nomem_asm_block",
        status: Status::Partial {
            gap: "Written asm register inputs with nomem are checked using worker-resolved pointer, reference or function-pointer types. Macro-expanded and non-register operand forms remain unchecked",
        },
    },
    Lint {
        name: "clippy::possible_missing_comma",
        status: Status::Partial {
            gap: "Direct array list elements split across lines by subtraction, multiplication or logical conjunction at the element indentation or less. Expanded arrays and edits are unchecked",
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
        name: "clippy::print_in_format_impl",
        status: Status::Partial {
            gap: "Directly written standard print, println, eprint and eprintln macro names within a Debug::fmt or Display::fmt method. Nested macro expansion and nonstandard formatting methods are unchecked",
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
        name: "clippy::ptr_arg",
        status: Status::Partial {
            gap: "Direct written function parameters spelled &Vec or &String, excluding direct capacity() uses. Type aliases, other body-use analysis, trait and foreign methods, ownership changes and fixes are not checked",
        },
    },
    Lint {
        name: "clippy::ptr_as_ptr",
        status: Status::Partial {
            gap: "Written same-mutability raw pointer casts with a resolved Sized destination and MSRV 1.38, including same-type casts, inferred targets and resolved standard null constructors. Aliased target syntax, invalid calls, macro expansions and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::ptr_cast_constness",
        status: Status::Partial {
            gap: "Explicit raw pointer casts with changed mutability, identical resolved pointees and MSRV checks. Selected standard null constructors support direct mutability edits for casts and methods. Standard address macros and reference cast chains into explicitly typed primitive pointer locals support selected inferred pointee edits. Other macro expansions, inferred pointees and lifetime-bearing types remain incomplete",
        },
    },
    Lint {
        name: "clippy::ptr_eq",
        status: Status::Partial {
            gap: "Written comparisons with proven pointer-preserving casts or paired pointer-to-usize casts. Expanded comparisons and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::ptr_offset_by_literal",
        status: Status::Partial {
            gap: "Written raw pointer offset and wrapping_offset with literal arguments under the effective MSRV. Includes machine edits for zero, positive and negative literals. Generated calls and unresolved receiver types remain unchecked",
        },
    },
    Lint {
        name: "clippy::ptr_offset_with_cast",
        status: Status::Partial {
            gap: "Written raw-pointer method calls with a resolved usize operand and local MSRV. Package MSRV, macros and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::pub_underscore_fields",
        status: Status::Partial {
            gap: "Written underscore-prefixed named struct fields with directly public visibility, including public modules. Hidden and standard marker fields are excluded according to the selected profile. Re-export-only fields, configured visibility policies, generated fields and fixes are unchecked",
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
        name: "clippy::question_mark",
        status: Status::Partial {
            gap: "Option and Result propagation with standard Into conversions, local macro inputs and retained success bodies. Borrowed let-else edits require review. Some direct edits, non-Copy guards, complex patterns and expansion-only branches remain unchecked",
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
            gap: "Written exclusive ranges ending in addition by a literal one, consumed directly by for loops, selected range methods or builtin indexing. Literal arguments to standard Vec::drain and selected independent Iterator parameters include inclusive edits. Other call arguments, expansion and other fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::range_zip_with_len",
        status: Status::Partial {
            gap: "Direct standard Vec iter().zip(0..same.len()) with worker evidence for the slice iterator, zip, len and collection. VecDeque, other iterator sources, aliases, expanded forms, binding suggestions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::rc_buffer",
        status: Status::Partial {
            gap: "Direct standard Rc or Arc of standard String, PathBuf, OsString or Vec in private fields and non-trait function signatures. Aliases, nested type positions, trait signatures, exported types, generated types, custom configuration and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::rc_clone_in_vec_init",
        status: Status::Partial {
            gap: "Direct standard Rc, Arc or weak pointer constructor repeated by the standard vector macro. Nested macro expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::read_line_without_trim",
        status: Status::Partial {
            gap: "Direct Stdin::read_line into a local followed by its first direct parse of standard bool, integer or float is checked. String comparisons, complex control flow and expanded calls are unchecked",
        },
    },
    Lint {
        name: "clippy::readonly_write_lock",
        status: Status::Partial {
            gap: "Direct standard RwLock::write calls bound to a non-underscore local with no written mutable borrow or direct assignment use. MIR consume and mutation analysis, aliases, nested scopes and other indirect mutations remain unchecked",
        },
    },
    Lint {
        name: "clippy::recursive_format_impl",
        status: Status::Partial {
            gap: "Selected formatting of self in Display or Debug implementations, including balanced borrows and dereferences in written Display write calls. Aliases, arbitrary expansion and indirect recursion remain unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_allocation",
        status: Status::Partial {
            gap: "Nested standard Box, Rc or Arc wrappers and direct reference payloads in non-exported signatures and fields. Aliases, allocator arguments, expanded types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_as_str",
        status: Status::Partial {
            gap: "Written String as_str followed by as_bytes or is_empty. Generated chains and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_async_block",
        status: Status::Partial {
            gap: "Written async and async move blocks that only await a local, a parameter or selected nested async blocks with Future evidence. General capture analysis, complex expressions, expansions and fixes remain unchecked",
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
        name: "clippy::redundant_closure_call",
        status: Status::Partial {
            gap: "Direct calls of written closures without return or propagation, plus a simple single-use named zero-argument closure. Nested call chains, early exits hidden in macros, stored closures and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_closure_for_method_calls",
        status: Status::Partial {
            gap: "Written single-parameter call arguments forwarding to safe nullary methods with unchanged by-value, shared or mutable receiver types. Stored closures, non-nullary calls, explicitly typed or lifetime-bound receivers, expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_comparisons",
        status: Status::Partial {
            gap: "Paired integer comparisons in one written conjunction over a stable place. Other scalar types, custom order, arbitrary expressions, macros and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_else",
        status: Status::Partial {
            gap: "Written return, break, continue and selected panic branches, including plain nested blocks and complete conditional exits. Direct calls, methods, dereference, negation and addition can prove divergence with type evidence. Other operators, expansion and more complex suggestions remain incomplete",
        },
    },
    Lint {
        name: "clippy::redundant_field_names",
        status: Status::Partial {
            gap: "Written record expressions with bare identifiers, including raw names and function-local MSRV. Invoked same-file macro_rules arms cover literal field and binding names with invocation levels. Substituted names, generated lint scopes, other macro output, inherited MSRV and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_guards",
        status: Status::Partial {
            gap: "Direct literal and binding match guards only when written syntax proves an equivalent pattern. Standard methods, references, custom equality and expansion remain unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_iter_cloned",
        status: Status::Partial {
            gap: "Direct standard Iterator cloned followed by count, plus map, for_each, all and any closures with shared reads of an inferred String parameter. Shared method receivers, core assert reads and move closures capturing derived values are covered. Moves, mutation, capturing the parameter by value, nonclosure callbacks, custom iterators, other consumers, generalized ownership analysis and intervening adapters are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_locals",
        status: Status::Partial {
            gap: "Unambiguous written rebindings of primitive locals and parameters. Destructuring, captures, nonprimitive drop behavior and expansions are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_pattern",
        status: Status::Partial {
            gap: "Written identifier bindings followed by a wildcard subpattern. Generated patterns and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_pattern_matching",
        status: Status::Partial {
            gap: "Direct standard variants and bool conditions, including written standard matches! calls on bool and discarded standard variants. Expansion sites, qualified macro patterns, complex guards and fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::redundant_pub_crate",
        status: Status::Partial {
            gap: "Written pub(crate) functions and inline modules plus local glob imports, including both braced and unbraced glob syntax, inside inline modules when worker reachability proves the parent and item are not exported. Out-of-line modules, other item kinds, named imports, macros, unresolved reachability and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_slicing",
        status: Status::Partial {
            gap: "Shared full-range borrows of resolved shared slices. Mutable reborrows and direct method contexts are skipped. Strings, nested dereference adjustments, macros and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_static_lifetimes",
        status: Status::Partial {
            gap: "Explicit static lifetimes on references to paths, arrays, slices and tuples in free constants and statics, including nested references. Callable and generic arguments, associated items, manifest MSRV, and macro output are excluded",
        },
    },
    Lint {
        name: "clippy::tests_outside_test_module",
        status: Status::Partial {
            gap: "Direct test functions outside written cfg(test) scopes in test targets. Generated tests, indirect cfg and cross-file ancestry remain incomplete",
        },
    },
    Lint {
        name: "clippy::redundant_test_prefix",
        status: Status::Partial {
            gap: "Written functions with a direct test attribute in an active test target. JSON includes tentative rename suggestions from written names. Collision checks lack semantic binding and cfg resolution. Indirect test attributes and expanded functions are unchecked",
        },
    },
    Lint {
        name: "clippy::ref_as_ptr",
        status: Status::Partial {
            gap: "Written borrows and named references cast to raw pointers with a proven common pointee and an applicable MSRV. Temporary operands are limited to runtime call arguments. Aliases, generated code, no_std fixes and borrow_as_ptr findings remain incomplete",
        },
    },
    Lint {
        name: "clippy::ref_option",
        status: Status::Partial {
            gap: "Single written borrowed Option parameter or return in private free functions. Aliases, exported signatures, multiple edits, closures and trait items remain unchecked",
        },
    },
    Lint {
        name: "clippy::ref_option_ref",
        status: Status::Partial {
            gap: "Direct shared references to Option of a shared reference, with same-file renamed imports. Aliases of the reference shape, generated types and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::regex_creation_in_loops",
        status: Status::Partial {
            gap: "Direct literal strings passed to dependency-resolved regex::Regex::new inside written loops without break expressions. Loop reachability and cycles, constants, RegexBuilder, RegexSet, bytes regex constructors and macro expansion are unchecked",
        },
    },
    Lint {
        name: "clippy::repeat_once",
        status: Status::Partial {
            gap: "Written repeat on str, String, arrays and slices with a count proved to be one by local integer evaluation. Generated calls, arbitrary compile-time expressions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::repeat_vec_with_capacity",
        status: Status::Partial {
            gap: "Direct standard vector repetition and iter repeat with an explicit capacity constructor. Renamed repeat imports, package minimum Rust version settings, macro-generated repetitions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::replace_box",
        status: Status::Partial {
            gap: "Standard boxed assignments with sized payloads, written binding shadowing and selected local and field moves. Full move analysis, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::repr_packed_without_abi",
        status: Status::Partial {
            gap: "Written packed or packed(N) on structs and unions without explicit C or Rust. Local and enclosing written Rust versions below 1.74 are excluded. Manifest versions, conditional representations and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::reserve_after_initialization",
        status: Status::Partial {
            gap: "Direct empty standard vector creation followed by reserve in the same block. Generated mutations and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::result_filter_map",
        status: Status::Partial {
            gap: "Direct standard Iterator filter on Result::is_ok followed by map of Result::unwrap, using standard associated paths or one-parameter closures. Mixed adapters, aliases, callback side effects and generated calls are unchecked",
        },
    },
    Lint {
        name: "clippy::result_large_err",
        status: Status::Partial {
            gap: "Standard Result with concrete error layout at the default 128-byte host threshold, including selected aliases, written closure signatures and explicit Ok arguments. Also checks generic tuple, array, struct and union lower bounds. Inferred errors, other generic layouts, configured thresholds and expansions remain incomplete",
        },
    },
    Lint {
        name: "clippy::result_map_or_into_option",
        status: Status::Partial {
            gap: "Standard Result map_or and map_or_else with a resolved Some function and direct None fallback. Generated operands, statements in fallback closures and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::result_map_unit_fn",
        status: Status::Partial {
            gap: "Discarded standard Result::map calls with direct function items or closures returning unit or never. Function pointers, expanded code and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::result_unit_err",
        status: Status::Partial {
            gap: "Direct standard Result return signatures with a written unit error type. Type aliases, closures, no_std MSRV behavior and macro output are unchecked",
        },
    },
    Lint {
        name: "clippy::return_and_then",
        status: Status::Partial {
            gap: "Written standard Option and Result and_then closures in direct return and tail positions, with a guard for reference payloads from receiver temporaries. Returned loop and labeled block breaks support edits for simple bindings with single-line expression bodies. Complex temporary ownership, generated calls and other edits remain unchecked",
        },
    },
    Lint {
        name: "clippy::reversed_empty_ranges",
        status: Status::Partial {
            gap: "Written integer ranges with literal or selected proven constant bounds, including builtin slicing and equal exclusive bounds in direct for loops. Other constants, escaped bytes, generated ranges and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::same_functions_in_if_condition",
        status: Status::Partial {
            gap: "Repeated complete written conditions containing direct function or method calls, including call chains and literal comparisons, in adjacent if/else-if chains. Resolution-based equivalence, different spellings of the same receiver or arguments, generated expressions and secondary locations are unchecked",
        },
    },
    Lint {
        name: "clippy::same_item_push",
        status: Status::Partial {
            gap: "A written wildcard for loop with one standard Vec::push of a literal, named integer constant, or immutable local initialized directly by a literal or constant. Allows one simple local binding in the loop body. Multiple pushes, loop-dependent or reassigned values, call-derived values, additional effects, custom methods and generated control flow are unchecked",
        },
    },
    Lint {
        name: "clippy::search_is_some",
        status: Status::Partial {
            gap: "Standard Iterator find, position and rposition plus standard str or String find with a string pattern, followed by is_some or is_none. Macro expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::seek_from_current",
        status: Status::Partial {
            gap: "The check resolves the standard Current constructor and requires an unsuffixed zero. Inherent seek calls on Seek implementors and package MSRV are outside this check. Generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::seek_to_start_instead_of_rewind",
        status: Status::Partial {
            gap: "The replacement only applies when a direct statement discards the result. Inherent seek calls on Seek implementors, nested discarded values, and package MSRV are outside this check. Generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::self_assignment",
        status: Status::Partial {
            gap: "Equivalent written paths, fields, dereferences and matching or simply evaluated indices, including commuted addition of a usize parameter and a literal. General index equivalence, shadowing and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::self_named_constructors",
        status: Status::Partial {
            gap: "Written associated functions with the type name and a written return type containing the same local type. Type aliases, macros and async constructor expansion remain unchecked",
        },
    },
    Lint {
        name: "clippy::self_named_module_files",
        status: Status::Partial {
            gap: "Conventional external .rs files with child modules in selected Cargo targets, including test targets. Roots, explicit path override files, inline modules, mod.rs, leaves and generated sources are excluded",
        },
    },
    Lint {
        name: "clippy::semicolon_if_nothing_returned",
        status: Status::Partial {
            gap: "Multiline written blocks with a tail proven to have unit type. Tails ending in a closing brace, unresolved types, generated blocks and fixes are unchecked",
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
        name: "clippy::serde_api_misuse",
        status: Status::Partial {
            gap: "Direct serde::de::Visitor implementations missing visit_str beside visit_string when no local serde module is declared. External identity, aliases and generated implementations are unchecked",
        },
    },
    Lint {
        name: "clippy::short_circuit_statement",
        status: Status::Partial {
            gap: "Written logical expressions directly used as statements. Macro expansion and type-dependent operator distinctions are unchecked",
        },
    },
    Lint {
        name: "clippy::should_implement_trait",
        status: Status::Partial {
            gap: "Inherent next methods with a written mutable receiver and Option return. Exported visibility, resolved output identity, other standard method signatures and macro-generated methods are unchecked",
        },
    },
    Lint {
        name: "clippy::should_panic_without_expect",
        status: Status::Partial {
            gap: "Bare written should_panic annotations in active source. Generated attributes, malformed expected values and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::similar_names",
        status: Status::Partial {
            gap: "Written function parameters, local bindings and match patterns with lexical scopes. Macro output and some conditional bindings are unchecked",
        },
    },
    Lint {
        name: "clippy::single_char_add_str",
        status: Status::Partial {
            gap: "Written standard String push_str and insert_str with one decoded scalar or a borrowed conversion from char. Generated arguments and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::single_char_lifetime_names",
        status: Status::Partial {
            gap: "Written lifetime declarations only. Lifetimes introduced through macro expansion remain unchecked",
        },
    },
    Lint {
        name: "clippy::single_char_pattern",
        status: Status::Partial {
            gap: "Direct written single-byte ordinary and raw string patterns on resolved standard str methods. Generated calls, associated-function syntax and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::single_component_path_imports",
        status: Status::Partial {
            gap: "Bare private or visibility-restricted imports in root and inline module item lists from edition 2018, including direct leaves of unprefixed groups. Earlier declarative macro definitions in the same scope suppress their own re-exports. Written self-qualified paths in direct module imports and ordinary source expressions and types are checked in the same file. Block imports, deeper grouping, cross-file resolution, generated imports and references, and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::single_element_loop",
        status: Status::Partial {
            gap: "Nonempty written loops over explicitly listed singleton arrays, references to them or direct iterator methods. Complex loop control flow, generated singleton collections and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::single_match",
        status: Status::Partial {
            gap: "Two written unguarded arms with an empty fallback and a wildcard or proven standard complementary pattern. Other product patterns, expanded matches and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::single_match_else",
        status: Status::Partial {
            gap: "Two written unguarded arms with a multi-statement fallback or an empty comment-bearing block. Other exhaustive patterns, expanded matches and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::single_range_in_vec_init",
        status: Status::Partial {
            gap: "Written arrays and standard vec macro calls containing one range. Nested macro inputs, qualified macro paths, expanded expressions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::size_of_in_element_count",
        status: Status::Partial {
            gap: "Written pointer and slice calls with resolved types and multiplicative size factors. Renamed functions, deeply nested factors, macros and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::size_of_ref",
        status: Status::Partial {
            gap: "Written calls with resolved argument types. Renamed functions, macro expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::skip_while_next",
        status: Status::Partial {
            gap: "Adjacent standard Iterator skip_while and next calls. Other adapters, custom skip_while methods returning standard iterators and generated chains are unchecked",
        },
    },
    Lint {
        name: "clippy::sliced_string_as_bytes",
        status: Status::Partial {
            gap: "Written str as_bytes on a bounded range of str or String. Full ranges are quiet. Named ranges, generated bounds and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::slow_vector_initialization",
        status: Status::Partial {
            gap: "Direct vector constructors followed by a zero resize or standard repeat and take. Length matching uses written expressions and generated sequences and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::some_filter",
        status: Status::Partial {
            gap: "Standard Some filter with a wildcard or unused underscore-prefixed binding. Generated calls, package MSRV settings and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::stable_sort_primitive",
        status: Status::Partial {
            gap: "Resolved standard slice sorts on primitives, borrowed strings and their array or tuple combinations. Unresolved element types, generated calls, exact type labels and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::string_add",
        status: Status::Partial {
            gap: "Written additions whose left expression resolves to standard String, including type aliases. Field, index and dereference projections, macro expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::string_add_assign",
        status: Status::Partial {
            gap: "Self-assignment additions to a direct local with resolved standard String type and matching local binding. Projected or complex place equality, macro expansions, indirect aliases and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::string_extend_chars",
        status: Status::Partial {
            gap: "Written String extension by standard chars of str or String. Generated chains, other dereferenced wrappers and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::string_from_utf8_as_bytes",
        status: Status::Partial {
            gap: "Written standard str from_utf8 on borrowed, two-ended exclusive range indexing of a standard as_bytes result. Generated bounds and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::string_slice",
        status: Status::Partial {
            gap: "Direct range indexing of str, String and Cow<str>, including explicit borrows. Indexing exemptions do not suppress this check. Generated code, custom Index implementations and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::strlen_on_c_strings",
        status: Status::Partial {
            gap: "Written direct strlen calls with one as_ptr argument are reported only when the worker resolves the actual libc function and standard CStr or CString receiver type. Macro expansions and other argument forms remain unchecked",
        },
    },
    Lint {
        name: "clippy::struct_excessive_bools",
        status: Status::Partial {
            gap: "Written named and tuple fields of primitive bool with the default threshold and default representation. Type aliases, conditional fields and configured thresholds are unchecked",
        },
    },
    Lint {
        name: "clippy::struct_field_names",
        status: Status::Partial {
            gap: "Names and common affixes on private written structs with at least three unconditional named fields. Exported visibility, custom settings, generated items, aliases for the all-Boolean check and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::suboptimal_flops",
        status: Status::Partial {
            gap: "Written primitive powf calls with bases two and e, square-root exponents or bounded integer exponents. Also checks written multiply-add arithmetic, assignments, squared-power addends and specialized and common logarithm bases. Suggests fixes for simple floating absolute values and explicit PI angle conversions. Other operations, general constant evaluation, macro expansions and other fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::suspicious_arithmetic_impl",
        status: Status::Partial {
            gap: "A single written binary operator in a written standard-path or same-file direct-import arithmetic impl that differs from its trait operator. Operator aliases, nested closure boundaries and multiple-operation semantic cases are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_assignment_formatting",
        status: Status::Partial {
            gap: "Direct assignments with negation, dereference or logical negation. Expanded assignments and edits are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_command_arg_space",
        status: Status::Partial {
            gap: "Direct Command::arg calls with a literal flag-like prefix and ASCII space are checked. Other whitespace, computed strings and expanded calls are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_doc_comments",
        status: Status::Partial {
            gap: "Grouped written outer doc comments whose content begins with an exclamation point. Generated or recovered comments and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_else_formatting",
        status: Status::Partial {
            gap: "Written else branches separated by whitespace, including the conventional Allman layout exception. Generated branches and comments within the branch separator are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_map",
        status: Status::Partial {
            gap: "Standard Iterator map followed by count with a direct or locally bound closure returning a non-unit value and no visible mutation. Indirect aliases, function pointers, complex control flow and generated calls remain unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_op_assign_impl",
        status: Status::Partial {
            gap: "A single written assignment operator in a written standard-path or same-file direct-import assignment impl that differs from its trait operator. Operator aliases, nested closure boundaries and multiple-operation semantic cases are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_open_options",
        status: Status::Partial {
            gap: "Creation is flagged when truncation is unspecified and append is absent or false. Tokio builders and extension chains are outside this check. Generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_operation_groupings",
        status: Status::Partial {
            gap: "Checks a single mismatched field in related comparisons or products. Suggests receiver repairs in short sums of direct field products. Other operand shapes, overloaded operator resolution, generated expressions and other suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_splitn",
        status: Status::Partial {
            gap: "Standard str and slice splitn and rsplitn with limits zero or one, including selected block-local usize constants and literal addition. Direct empty string and array literals are skipped. Other empty values, arbitrary constants and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_to_owned",
        status: Status::Partial {
            gap: "Resolved standard ToOwned calls returning Cow take precedence over implicit_clone. Generated calls, type-specific wording and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::suspicious_unary_op_formatting",
        status: Status::Partial {
            gap: "Adjacent operators in written binary expressions with negation, dereference or logical negation. Expanded expressions and edits are unchecked",
        },
    },
    Lint {
        name: "clippy::swap_ptr_to_ref",
        status: Status::Partial {
            gap: "Resolved direct standard mem::swap calls with either argument written as a mutable borrow of a raw-pointer dereference. Other pointer-derived expressions, macro expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::swap_with_temporary",
        status: Status::Partial {
            gap: "Direct standard swap imports or qualified std::mem::swap calls where one mutable reference wraps a direct temporary call and the other is a simple local place. Alias resolution, arbitrary dereference chains and macro expansions are unchecked",
        },
    },
    Lint {
        name: "clippy::tabs_in_doc_comments",
        status: Status::Partial {
            gap: "Runs of literal tabs in written line and block documentation comments. Macro-generated comments and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::temporary_assignment",
        status: Status::Partial {
            gap: "Direct projections through written tuple and record values with explicit initializers. Adjusted places, inferred projections and expansions are unchecked",
        },
    },
    Lint {
        name: "clippy::test_attr_in_doctest",
        status: Status::Partial {
            gap: "First test attribute in an executable top-level written Rust fence. Nested or indented code blocks, generated documentation and additional primary spans are unchecked",
        },
    },
    Lint {
        name: "clippy::to_digit_is_some",
        status: Status::Partial {
            gap: "Written char to_digit calls followed by standard Option is_some, with primitive character and method evidence. Const MSRV gating, qualified aliases and macro expansion remain unchecked",
        },
    },
    Lint {
        name: "clippy::to_string_in_format_args",
        status: Status::Partial {
            gap: "Plain Display placeholders with standard ToString and Display evidence. Covers selected dereference adjustments. Complex formatting, expanded arguments and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::to_string_trait_impl",
        status: Status::Partial {
            gap: "Written implementations of the resolved standard ToString trait. Generated implementations and edits are unchecked",
        },
    },
    Lint {
        name: "clippy::todo",
        status: Status::Partial {
            gap: "Written invocations of the resolved standard todo macro, including qualified paths and resolved aliases. Macro-generated calls are unchecked",
        },
    },
    Lint {
        name: "clippy::too_long_first_doc_paragraph",
        status: Status::Partial {
            gap: "Simple first paragraphs across line comments on directly public items. Re-exported visibility, private-item configuration, block comments and complex Markdown are unchecked",
        },
    },
    Lint {
        name: "clippy::too_many_arguments",
        status: Status::Partial {
            gap: "Direct Rust signatures only. Explicit ABIs, expansions and target-specific parameter selection remain partial",
        },
    },
    Lint {
        name: "clippy::too_many_lines",
        status: Status::Partial {
            gap: "Counts non-comment lines in written function bodies. Expanded functions and comment markers inside literals may differ",
        },
    },
    Lint {
        name: "clippy::toplevel_ref_arg",
        status: Status::Partial {
            gap: "Written function parameters and initialized local bindings. Expanded bindings are unchecked",
        },
    },
    Lint {
        name: "clippy::trailing_empty_array",
        status: Status::Partial {
            gap: "Written structs with default representation and zero-length final array fields, including resolved integer constants, direct const function calls and supported arithmetic. Array aliases, indirect calls, expanded attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::transmute_bytes_to_str",
        status: Status::Partial {
            gap: "Resolved standard transmute calls from shared or mutable byte-slice references to string references with matching mutability. Const-specific unchecked UTF-8 suggestions, macro expansion and non-written type relations remain unchecked",
        },
    },
    Lint {
        name: "clippy::transmute_int_to_bool",
        status: Status::Partial {
            gap: "Written standard transmute calls with resolved source and target types. Renamed functions, macros, unresolved layouts and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::transmute_int_to_non_zero",
        status: Status::Partial {
            gap: "Written standard transmute calls with resolved source and target types. Renamed functions, macros, unresolved layouts and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::transmute_null_to_fn",
        status: Status::Partial {
            gap: "Standard transmute from zero, null pointer constructors, selected named null constants and unsigned MIN casts to function pointers. Other constant propagation, expansions and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::transmute_ptr_to_ptr",
        status: Status::Partial {
            gap: "Written standard transmutes between raw pointer types or distinct non-const reference types. Suggestions, generated calls and some unresolved type relations remain unchecked",
        },
    },
    Lint {
        name: "clippy::transmute_ptr_to_ref",
        status: Status::Partial {
            gap: "Standard raw pointer to reference transmutes and selected visible single-field wrappers with primitive, reference or slice pointees. Direct pointer fixes, generic types, renamed functions and expansion remain unchecked",
        },
    },
    Lint {
        name: "clippy::transmutes_expressible_as_ptr_casts",
        status: Status::Partial {
            gap: "Resolved standard transmute calls between written raw or function pointer inputs and integer, function-pointer or raw-pointer outputs. Compiler cast legality, const contexts, adjusted references, other cast kinds and macro expansion remain unchecked",
        },
    },
    Lint {
        name: "clippy::transmuting_null",
        status: Status::Partial {
            gap: "Standard transmute from zero, null pointer constructors, selected named null constants and unsigned MIN casts to references. Other constant propagation, expansions and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::trim_split_whitespace",
        status: Status::Partial {
            gap: "Written standard trim, trim_start or trim_end directly before split_whitespace, including resolved dereference receivers. Generated chains and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::trait_duplication_in_bounds",
        status: Status::Partial {
            gap: "Resolved duplicate trait bounds with matching primitive type arguments in one written bound list. Also checks matching inline and where bounds and repeated Self supertraits with simple Item equalities. Borrowed dyn objects with at least three plain trait paths have review edits. Pairs of matching Item projections or equal decimal constants declared directly on the trait in simple where predicates and paired bracketed const bounds on type parameters have resolved edits. Other trait objects, general associated bindings, callable signatures, other projections, other const bounds, expansions and other fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::type_complexity",
        status: Status::Partial {
            gap: "Scores written signatures, fields, constants and local annotations and gives them priority over nested collection checks. Desugared type forms and expanded declarations are unchecked",
        },
    },
    Lint {
        name: "clippy::type_id_on_box",
        status: Status::Partial {
            gap: "Direct type_id calls on locals with a written Box<dyn Trait> binding. Type aliases, adjusted receiver types, source signatures and custom method identity are unchecked",
        },
    },
    Lint {
        name: "clippy::type_repetition_in_bounds",
        status: Status::Partial {
            gap: "Textually equal type predicates in a single where clause or paired with inline bounds, with the default bound threshold. Higher-ranked predicates, alternate spellings, configured thresholds and fixes are excluded",
        },
    },
    Lint {
        name: "clippy::unbuffered_bytes",
        status: Status::Partial {
            gap: "The adjusted Read receiver must lack a BufRead implementation. Unknown or incompletely modeled receiver types can be missed. Generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unconditional_recursion",
        status: Status::Partial {
            gap: "Direct tail comparisons of self with the named operand in written PartialEq eq and ne methods. Trait identity, resolved operand types, default/from/to_string recursion, conditional-return analysis, macros and generated impls remain unchecked",
        },
    },
    Lint {
        name: "clippy::unicode_not_nfc",
        status: Status::Partial {
            gap: "Written strings, characters and supported standard formatting literals when non_ascii_literal is allowed. Other macro origins and suggested replacements are unchecked",
        },
    },
    Lint {
        name: "clippy::uninit_assumed_init",
        status: Status::Partial {
            gap: "Standard uninitialized MaybeUninit followed by assume_init. Uses bounded element and field checks. Full layout validity, complex generic payloads, macros and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::uninit_vec",
        status: Status::Partial {
            gap: "Adjacent allocation, assignment or reserve before standard Vec::set_len on the same binding. Uses bounded element validity checks. Complex control flow, full layout validity, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::uninlined_format_args",
        status: Status::Partial {
            gap: "Referenced positional and named arguments whose expressions are unqualified paths, including dynamic width and precision arguments. Captured-variable resolution, non-path mixed arguments, edition-dependent behavior, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unit_arg",
        status: Status::Partial {
            gap: "Direct call arguments with worker-proven unit type, excluding unit literals and path expressions. Method receivers, macro expansions and compiler desugaring are unchecked",
        },
    },
    Lint {
        name: "clippy::unit_cmp",
        status: Status::Partial {
            gap: "Written comparisons and standard equality and inequality assertions, including debug variants, with a worker-proven unit left operand. Explicit unit assertion arguments are skipped. Macro aliases, indirect expansions and exact messages remain unchecked",
        },
    },
    Lint {
        name: "clippy::unit_hash",
        status: Status::Partial {
            gap: "Written hash method calls whose receiver has worker-proven unit type. Standard Hash method resolution is not verified, and macro expansions are unchecked",
        },
    },
    Lint {
        name: "clippy::unit_return_expecting_ord",
        status: Status::Partial {
            gap: "Written sort_by_key and selected slice is_sorted_by_key closures with worker-proven unit output. Other Ord or PartialOrd bounds, function items and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_cast",
        status: Status::Partial {
            gap: "Direct casts between identical resolved primitives with a canonical target. Simple returned parameters, suffixed locals and closure inputs require unadjusted expression evidence. Call-initialized locals can use a proven builtin return type, including primitive import renames. Inherent primitive powi and selected trait method results match when the written target is the same builtin float and the use preserves inference. Written nonzero decimal integer literals, including direct unary-negative literals, also match when their magnitude fits the pinned f32 or f64 bit threshold. Selected Boolean literals, borrowed suffixed locals, negative literals, dereferenced and overloaded receivers and written assertion operands have checked fixes. Other inferred bindings, alias targets, pointer edits and general expansions remain partial",
        },
    },
    Lint {
        name: "clippy::unnecessary_clippy_cfg",
        status: Status::Partial {
            gap: "Direct cfg_attr(clippy, level(clippy::lint)) written syntax. Mixed lists, unusual whitespace and non-direct attribute forms are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_debug_formatting",
        status: Status::Partial {
            gap: "Debug placeholders in standard output and format macros for Path, OsStr and one Deref target, plus literal captures forwarded by anyhow. Excludes written test functions and resolved Debug impls. Other forwarding macros, configured MSRV, indirect test scopes, generated operands and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_fallible_conversions",
        status: Status::Partial {
            gap: "Fixed-width integer widening through standard try_from and inferred try_into or qualified conversions followed by unwrap or expect. User-defined From implementations, generic obligations, renamed functions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_filter_map",
        status: Status::Partial {
            gap: "Written Iterator::filter_map closures with standard Some, None, boolean then_some and simple branches or returns. Non-Copy filtering, generated callbacks and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_find_map",
        status: Status::Partial {
            gap: "Written Iterator::find_map closures with standard Some, None, boolean then_some and simple branches or returns. Non-Copy filtering, generated callbacks and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_first_then_check",
        status: Status::Partial {
            gap: "Written slice first followed by standard Option presence checks. Expanded calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_fold",
        status: Status::Partial {
            gap: "Literal standard Iterator folds with identity initial values and direct reducers, plus standard Option iterator folds with reusable initial values. Macro expansion, type-inference-sensitive suggestions and side-effecting short-circuit semantics are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_get_then_check",
        status: Status::Partial {
            gap: "Written get followed by standard Option presence checks on directly held standard maps and sets. Expanded calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_lazy_evaluations",
        status: Status::Partial {
            gap: "Direct safe literals, paths, fields and standard variant values in supported Option and Result fallback methods. Checks primitive arithmetic in bool::then with constant operands and selected runtime operands. Preserves bind_instead_of_map priority. Skips unwrap_or_else after map. Complex fallback expressions, macros and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_literal_bound",
        status: Status::Partial {
            gap: "Written functions and methods returning elided shared str references with a direct string-literal tail and only literal explicit returns. Conditional tail expressions, generated code, other string type spellings and lifetime-resolved aliases remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_literal_unwrap",
        status: Status::Partial {
            gap: "Written Option and Result extraction from standard variants, including simple immutable local initializers. Generated and qualified calls, indirection and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_map_on_constructor",
        status: Status::Partial {
            gap: "Standard Option and Result constructors with matching map or map_err and a directly written function path. Constructor renames, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_map_or",
        status: Status::Partial {
            gap: "Option and Result predicates, eligible literal comparisons, standard assertion operands and Result boolean queries. General eager operands, generated receivers and drop-sensitive variant fixes remain partial",
        },
    },
    Lint {
        name: "clippy::unnecessary_min_or_max",
        status: Status::Partial {
            gap: "Written integer Ord min and max calls on simple literals or proven integer extrema. General constant pairs, noninteger values, generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_mut_passed",
        status: Status::Partial {
            gap: "Direct calls to unique same-scope written functions, preceding same-block function pointers, and unique same-file inherent methods whose receiver is a simple nominal local or immediate-body typed parameter. Explicit mutable-reference arguments are checked against shared-reference or raw-const-pointer parameters. Aliases, generic receivers, trait dispatch, cross-file lookup, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_operation",
        status: Status::Partial {
            gap: "Written statement expressions containing a call beneath a syntactic wrapper. Drop behavior, const contexts, overloaded operators, expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_option_map_or_else",
        status: Status::Partial {
            gap: "Builtin Option map_or_else with direct identity closures, exact local temporary forwarding, flat tuple destructuring and reconstruction, explicit tail returns, or the resolved convert::identity function. Side effects, changed or shadowed values, component reordering, macros and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::undocumented_unsafe_blocks",
        status: Status::Partial {
            gap: "Written unsafe blocks with // SAFETY: in preceding line comments, including same-line let initializers and direct assignment values. Inner comments, block comments, attributes between the comment and block, generated blocks, unsafe impls and Clippy comment-placement configuration are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_owned_empty_strings",
        status: Status::Partial {
            gap: "Resolved String::new and String::from with a direct empty string literal, passed by shared reference where the adjusted argument type is str. Other empty constructors, macro expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_result_map_or_else",
        status: Status::Partial {
            gap: "Builtin Result map_or_else with direct identity closures, exact local temporary forwarding, flat tuple destructuring and reconstruction, and explicit tail returns. Side effects, changed or shadowed values, component reordering, macros and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_safety_doc",
        status: Status::Partial {
            gap: "Recognized safety headings on written safe traits, exported safe functions and methods, and fields with a written unsafe_fields feature. Complex Markdown, generated items and conditional documentation are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_self_imports",
        status: Status::Partial {
            gap: "Written prefixed groups whose only leaf is self, including nested groups and aliases. Generated imports and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_sort_by",
        status: Status::Partial {
            gap: "Standard stable and unstable sort closures using direct integer ordering or symmetric integer keys, including copied fields, or calls returning owned String. Mirrored destructuring supports copied bindings and integer arithmetic. Rest patterns, other key types and fixes remain incomplete",
        },
    },
    Lint {
        name: "clippy::while_float",
        status: Status::Partial {
            gap: "Direct binary while conditions with floating point operands. Expanded conditions remain incomplete",
        },
    },
    Lint {
        name: "clippy::zero_sized_map_values",
        status: Status::Partial {
            gap: "Checks resolved standard HashMap and BTreeMap types, including aliases, inferred annotations and constructor paths, when the value layout is known. Expanded types and automatic replacements remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_to_owned",
        status: Status::Partial {
            gap: "Resolved ownership conversions immediately borrowed and coerced back to the borrowed type, standard str or array copies directly before split, and supported copies passed to independent generic AsRef or Deref function arguments. Also checks direct iteration over standard copies of immutable slice bindings. Checks standard UTF-8 allocations immediately borrowed as str and borrowed String or Vec keys passed to HashSet removal. Checks standard copied and cloned slice iterators in written for loops whose items only need shared access. Checks custom implementations of standard ToString with an AsRef<str> alternative in selected borrow, argument, boxed result and split contexts. Checks string literal conversions forwarded into a matching single opaque return. Other conversions, shared generic parameters, other method and iterator contexts and generated calls remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_trailing_comma",
        status: Status::Partial {
            gap: "Resolved builtin std::println! invocations with a trailing comma before the closing delimiter, including qualified paths, delimiter variants and earlier line breaks. Other format macros, aliases, comments after the comma, line breaks adjacent to the comma, macro-generated calls and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_unwrap",
        status: Status::Partial {
            gap: "Direct standard Option and Result guards with a checked unwrap of the same receiver. Includes standard as_ref and as_mut on a checked local in a direct success arm. Includes selected compound guards, borrowed projections, sibling writes, single format arguments and direct local macro templates with mapped provenance. More complex mutations, nested branches, general expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_unwrap_unchecked",
        status: Status::Partial {
            gap: "Direct standard str::from_utf8 calls and direct calls to nongeneric local inherent methods or associated functions whose same-impl unsafe sibling has matching declared ABI, parameter bindings, resolved parameter types, visibility and unwrapped Option or Result return type. Free functions, trait methods, cross-impl siblings, generated calls and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::unnecessary_wraps",
        status: Status::Partial {
            gap: "Written successful early returns and conditional tails, plus direct Ok calls with resolved Result aliases, exported API guards and standard assertions. Complex control flow, other macro bodies, complex aliases and fixes remain unchecked",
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
        name: "clippy::unneeded_wildcard_pattern",
        status: Status::Partial {
            gap: "Direct tuple, tuple struct and record patterns. Expanded patterns are unchecked",
        },
    },
    Lint {
        name: "clippy::unnested_or_patterns",
        status: Status::Partial {
            gap: "Direct patterns with conservative structural equality. Macro expansions are unchecked",
        },
    },
    Lint {
        name: "clippy::unreadable_literal",
        status: Status::Partial {
            gap: "Long written integer and fractional digit sequences in supported bases. Exponent groups, expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::unsafe_removed_from_name",
        status: Status::Partial {
            gap: "Direct and grouped unsafe import aliases. Generated imports remain incomplete",
        },
    },
    Lint {
        name: "clippy::unseparated_literal_suffix",
        status: Status::Partial {
            gap: "Written integer and float suffixes without a preceding underscore. Expanded tokens and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unsound_collection_transmute",
        status: Status::Partial {
            gap: "Written standard transmute calls with resolved source and target types. Renamed functions, macros, unresolved layouts and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::unused_async",
        status: Status::Partial {
            gap: "Private written async free functions and inherent methods with no direct await in their own body, excluding nested async blocks, nested functions, non-call function-value references and todo or unimplemented stubs. Trait methods, public functions, macro-generated syntax, name resolution across shadowing or import aliases, async functions referenced from another file and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::unused_async_trait_impl",
        status: Status::Partial {
            gap: "Written trait implementation methods with no direct await in their own future, excluding nested async blocks, nested functions, syntactically uninhabited never-type receivers, and todo or unimplemented stubs. Clippy and nagz compatibility profiles also check written inherent methods with no explicit parameters beyond an optional receiver, a directly written primitive non-unit output, a tail expression and no todo or unimplemented stub. Other argument shapes, output aliases, trait declarations, macro expansions, async-trait attribute expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::unused_enumerate_index",
        status: Status::Partial {
            gap: "Standard enumerate consumed by loops and selected iterator methods, directly or through an immutable local initializer. Other bindings, generated code and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unused_format_specs",
        status: Status::Partial {
            gap: "Written options on standard formatting arguments, marked local println forwarding, and short literal widths for selected traits. Other wrappers, generated arguments and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::unused_io_amount",
        status: Status::Partial {
            gap: "Written discarded counts from resolved standard, futures and Tokio read or write extension calls, including direct await, result wrappers, if-let and simple two-arm match forms. Calls through stored futures, macro expansions, other asynchronous traits and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::unused_self",
        status: Status::Partial {
            gap: "Non-exported methods in direct inherent implementations, including pub methods on private nominal types, with explicit or typed receivers. Direct exported types are excluded; re-export reachability, macro expansion and automatic edits are unchecked",
        },
    },
    Lint {
        name: "clippy::unused_unit",
        status: Status::Partial {
            gap: "Direct function return types explicitly written as empty tuples. Callable outputs, unit expressions, never-type fallback and macro expansion remain unchecked",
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
            gap: "Written Option and Result calls with proven default fallbacks, including selected Vec and String forms. Edits for typed standard map entries, local Some(String::new()) and bare numeric default blocks. Other constructors, generated calls and general suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::unwrap_used",
        status: Status::Partial {
            gap: "Option and Result calls in the source and in macro arguments. Qualified calls inside macros, derive and procedural macros, exact test scopes and target agreement are missing",
        },
    },
    Lint {
        name: "clippy::upper_case_acronyms",
        status: Status::Partial {
            gap: "Written non-public type names and enum variants at the default acronym threshold. Aggressive mode, generated names and effective reachability are unchecked",
        },
    },
    Lint {
        name: "clippy::use_self",
        status: Status::Partial {
            gap: "Written constructor patterns, constructor and associated expression paths, inherent and trait impl declarations, and recursive struct and enum fields with unchanged generic arguments. Recursive fields honor the Clippy setting and MSRV. Other type and expression positions, expansions and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::useless_asref",
        status: Status::Partial {
            gap: "Resolved standard AsRef and AsMut calls whose receiver and result have the same referent type and the receiver has at least as many references. Option and Result map-clone cases, generic and closure exceptions, macro expansions and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::useless_attribute",
        status: Status::Partial {
            gap: "Written lint levels on use and extern crate items with selected import exemptions, including a simple active cfg_attr(clippy, ...) on extern crate. Nested predicates, compiler-resolved lint identities and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::useless_borrows_in_formatting",
        status: Status::Partial {
            gap: "Written explicit borrows used as Display or Debug values and explicit dynamic width or precision arguments, when the worker proves the peeled type is Sized and implements that trait. Implicit captures, other format traits, generated arguments and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::useless_concat",
        status: Status::Partial {
            gap: "Written unqualified standard concat calls with parentheses and zero or one literal, including selected direct format arguments. Macro-generated arguments, generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::useless_conversion",
        status: Status::Partial {
            gap: "Direct core From and Into conversions, TryFrom calls and TryInto methods with matching input and Result success types, redundant IntoIterator method calls, and identity From and Into items passed to Option, Result, ControlFlow, or Iterator mapping. Direct call arguments also support single-use generic parameters with a sole core IntoIterator bound, including borrowed and copied dereference targets producing the same iterator. Selected free functions with one additional unary trait obligation are checked by substitution. Other bounds, moves through dereference, other mappings, generated calls and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::useless_format",
        status: Status::Partial {
            gap: "Written standard format calls without placeholders or with one plain string argument or capture. Also suggests to_string for selected plain String calls forwarded through local declarative wrappers. Other generated calls, computed format strings and other fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::useless_nonzero_new_unchecked",
        status: Status::Partial {
            gap: "Direct standard NonZero constructor calls with a literal nonzero argument in written const contexts at supported scoped MSRV. Constant aliases and expressions, multiple statements, expansions and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::useless_transmute",
        status: Status::Partial {
            gap: "Resolved standard transmute between equal types or from references to raw pointers. Skips types with possible erased lifetimes. Complex projections, macro expansion and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::useless_vec",
        status: Status::Partial {
            gap: "Direct vector literals in selected slice and iteration contexts with the default stack limit. Immediate indexing differs from indexing a local. Checks small forwarded integer lists and repeats used for iteration in local declarative macros with array edits. Configured stack limits, other generated uses and other fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::vec_box",
        status: Status::Partial {
            gap: "Direct Vec of Box with a concrete sized payload smaller than 4096 bytes. Explicit allocator pairs require equal resolved types. A single allocator must resolve to Global. Suggestions use the written payload. Generic layouts, configured thresholds, re-exports and generated types remain incomplete",
        },
    },
    Lint {
        name: "clippy::vec_init_then_push",
        status: Status::Partial {
            gap: "Direct empty or constant-capacity standard vector creation and consecutive pushes. Subsequent mutation is approximated and macro-generated sequences and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::vec_resize_to_zero",
        status: Status::Partial {
            gap: "Resolved standard vector resize with two integer literals and a zero count. Generated calls and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::verbose_bit_mask",
        status: Status::Partial {
            gap: "Written bitwise AND with a trailing contiguous low-bit integer literal above the default threshold compared to a literal zero on the right. Generated expressions, configurable thresholds and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::volatile_composites",
        status: Status::Partial {
            gap: "Standard pointer and NonNull methods and direct std or core ptr calls on concrete repr(C) records with at least two integer fields and local nongeneric multi-variant enums with payloads or no explicit representation. Other layouts, aliases of functions and expansions remain unchecked",
        },
    },
    Lint {
        name: "clippy::waker_clone_wake",
        status: Status::Partial {
            gap: "Direct clone().wake() method chains whose clone result has the standard Waker type. Other call shapes, macro expansion and unavailable type answers remain unchecked",
        },
    },
    Lint {
        name: "clippy::while_immutable_condition",
        status: Status::Partial {
            gap: "Simple written predicates with assignment and mutable borrow checks, including selected mutable borrows of same-block shadow bindings. Calls, fields, statics, other shadowing, inferred mutation and macros remain unchecked",
        },
    },
    Lint {
        name: "clippy::while_let_loop",
        status: Status::Partial {
            gap: "Written loops whose source contains a let pattern and break in a conditional shape. Control flow, drop timing, nested breaks and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::while_let_on_iterator",
        status: Status::Partial {
            gap: "Written Iterator::next loops with a standard Some pattern and no body reuse. Header edits cover direct sized owned locals or mutable self with resolved uses after the loop. Field, reference-local, unsized, complex index and macro-origin edits remain unchecked",
        },
    },
    Lint {
        name: "clippy::wildcard_enum_match_arm",
        status: Status::Partial {
            gap: "Final unguarded catch-alls for several variants or open enums. Excludes standard Option and Result and doc-hidden variants of foreign non-exhaustive enums. Complex subpatterns, configured arms and generated matches remain incomplete",
        },
    },
    Lint {
        name: "clippy::wildcard_imports",
        status: Status::Partial {
            gap: "Used private crate-qualified and unqualified glob imports that resolve to direct public functions, structs, enums, unions, constants, statics and modules in an inline module in the same file. Includes single-name replacements for private ancestor functions and selected function-local nested and whitespace-split glob imports of direct functions. Function-local crate paths can follow one public self glob to functions, unit structs and enums. General nested and external modules, other reexports, competing imports, enum globs, expansions, broader suggestions and configuration remain unchecked",
        },
    },
    Lint {
        name: "clippy::wildcard_in_or_patterns",
        status: Status::Partial {
            gap: "Direct match arms with a known scrutinee type. Expanded or-patterns are unchecked",
        },
    },
    Lint {
        name: "clippy::write_literal",
        status: Status::Partial {
            gap: "Written string, character and boolean arguments used once in plain placeholders of resolved write macros. Generated formats and fixes are unchecked",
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
        name: "clippy::wrong_self_convention",
        status: Status::Partial {
            gap: "Written shorthand receivers on non-exported inherent methods and trait declarations. Worker checks Copy for unresolved by-value as_ and is_ receivers and inherent to_ receivers. Effective re-exports, explicit receivers and non-default configuration remain unchecked",
        },
    },
    Lint {
        name: "clippy::wrong_transmute",
        status: Status::Partial {
            gap: "Written standard transmute calls with resolved source and target types. Renamed functions, macros, unresolved layouts and fixes remain unchecked",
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
    Lint {
        name: "clippy::zero_ptr",
        status: Status::Partial {
            gap: "Integer zero literals cast to a written raw pointer, with direct local MSRV overrides. Package MSRV, macros and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::zero_repeat_side_effects",
        status: Status::Partial {
            gap: "Written array and standard unqualified vec repeats with a literal zero count and a nested call or other recognized effectful expression. Other side effects, constant counts, generated repeats and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::zombie_processes",
        status: Status::Partial {
            gap: "Written Command::spawn results and directly discarded calls returning builtin Child are checked for a same-block wait call. Simple if branches and explicit early returns are checked. Nested control flow, aliases and macro expansion remain incomplete",
        },
    },
    Lint {
        name: "clippy::zst_offset",
        status: Status::Partial {
            gap: "Written raw-pointer and NonNull calls with known pointee layout. Generic layouts, macros and fixes remain unchecked",
        },
    },
];

#[cfg(test)]
#[path = "tests/registry.rs"]
mod tests;
