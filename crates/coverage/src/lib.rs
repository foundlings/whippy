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
        name: "clippy::manual_non_exhaustive",
        status: Status::Partial {
            gap: "Written public structs with one nonpublic unit field and public enums with one unused hidden unit variant. Reexports, cross-file visibility and uses, generated declarations, aliases and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::partialeq_ne_impl",
        status: Status::Partial {
            gap: "Written ne overrides using the prelude name without visible shadowing or explicit core or std paths. Imported aliases, cross-file shadowing, macro expansion and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::struct_excessive_bools",
        status: Status::Partial {
            gap: "Written named and tuple fields of primitive bool with the default threshold and default representation. Type aliases, conditional fields and configured thresholds are unchecked",
        },
    },
    Lint {
        name: "clippy::init_numbered_fields",
        status: Status::Partial {
            gap: "Written numbered record initializers without a base, with ordered fields or independently evaluated names and literals. Cross-file type aliases, other reorderable values and expanded code are unchecked",
        },
    },
    Lint {
        name: "clippy::trailing_empty_array",
        status: Status::Partial {
            gap: "Written structs with default representation and zero-length final array fields, including resolved integer constants and supported arithmetic. Array aliases, constant calls, expanded attributes and fixes are unchecked",
        },
    },
    Lint {
        name: "dead_code",
        status: Status::Partial {
            gap: "Unreferenced private functions in self-contained ASCII roots and direct nested functions of entry points or exported functions. External modules, general reachability, recursive groups, other items, uncertain macros and fixes remain unchecked",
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
            gap: "Reached cfg and cfg_attr names with built-in and manifest declarations. Values, cfg! calls, build script declarations, custom flags, generated attributes and fixes remain unchecked",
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
        name: "clippy::clone_on_copy",
        status: Status::Partial {
            gap: "Written method and qualified calls to the standard Clone trait, including by-value chains. Generated calls and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::default_numeric_fallback",
        status: Status::Partial {
            gap: "Direct i32 and f64 literals in isolated unused unannotated bindings and independent generic arguments to free functions and methods with ordinary receivers. Includes discarded single-field generic struct and qualified enum constructors, inferred literal results of unused synchronous closures and integer literal matches ending in a wildcard. The Clippy profile also checks unsuffixed i32 and f64 results of direct synchronous closures in unannotated bindings with explicit outputs or later constraints. Flat standard vec lists of unsuffixed integer or float literals are checked in isolated unused untyped bindings. Other inference origins, other patterns, generated literals, other macro inputs, and custom targets remain unchecked",
        },
    },
    Lint {
        name: "clippy::redundant_field_names",
        status: Status::Partial {
            gap: "Written record expressions with bare identifiers, including raw names and function-local MSRV. Invoked same-file macro_rules arms cover literal field and binding names with invocation levels. Substituted names, generated lint scopes, other macro output, inherited MSRV and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::collapsible_if",
        status: Status::Partial {
            gap: "Source only; macro arguments and definitions are not checked",
        },
    },
    Lint {
        name: "dropping_copy_types",
        status: Status::Partial {
            gap: "Calls written in the source; macro arguments and definitions are not checked",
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
        name: "clippy::disallowed_types",
        status: Status::Partial {
            gap: "Paths and imports in the source. Uses inside macro arguments and definitions and renames made in another file are missed. Changed mode compares configured paths at package scope only",
        },
    },
    Lint {
        name: "clippy::eq_op",
        status: Status::Partial {
            gap: "Direct primitive operations on matching paths, including grouped paths. Calls, fields, generated expressions, overloaded operators, arbitrary equivalence and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::expect_used",
        status: Status::Partial {
            gap: "Option and Result calls in the source and in macro arguments. Qualified calls inside macros, derive and procedural macros, exact test scopes and target agreement are missing",
        },
    },
    Lint {
        name: "clippy::indexing_slicing",
        status: Status::Partial {
            gap: "Direct array, slice and Vec access under default settings, plus source-written local ADTs with applicable inherent get returning Option. External ADTs, strings, macro-generated operations, unresolved bounds and fixes remain unchecked",
        },
    },
    Lint {
        name: "clippy::out_of_bounds_indexing",
        status: Status::Partial {
            gap: "Known-length arrays, including references, direct integer constants and range endpoints. Unknown lengths, runtime bounds, slices and Vec, custom Index implementations, generated access and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::ineffective_bit_mask",
        status: Status::Partial {
            gap: "Ordered comparisons with fixed-width unsigned OR and XOR masks and known thresholds. Signed values, pointer widths, expanded code and suggestions remain unchecked",
        },
    },
    Lint {
        name: "clippy::integer_division",
        status: Status::Partial {
            gap: "Direct written division for primitive integers and standard NonZero divisors, including explicitly dereferenced integers. Includes primitive integer divisions written in core debug_assert_eq arguments. Assignments, other macro contexts, generated operators and custom overloads are unchecked",
        },
    },
    Lint {
        name: "clippy::large_enum_variant",
        status: Status::Partial {
            gap: "Host layouts with known tuple components counted separately when generic parameters prevent a full layout. Unmeasurable generic leaves contribute no known bytes. Enums under a path attribute macro or written by a macro are missed. With --changed, an unchanged enum is rechecked for a held type that a changed file declares, including transitive local path dependents. Name collisions, constants and generated declarations remain gaps",
        },
    },
    Lint {
        name: "clippy::let_underscore_must_use",
        status: Status::Partial {
            gap: "Statements in the source. Macro arguments and definitions are missed",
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
        name: "clippy::match_overlapping_arm",
        status: Status::Partial {
            gap: "First crossing of written integer ranges and literals with unguarded arms and simple resolved named integer constants. Other types, attributes on arms, compound constants, generated arms and secondary locations are missing",
        },
    },
    Lint {
        name: "clippy::match_same_arms",
        status: Status::Partial {
            gap: "Matches written in the source with textually equal bodies that declare no item. Arms are merged only where the patterns between certainly match other values",
        },
    },
    Lint {
        name: "clippy::mod_module_files",
        status: Status::Partial {
            gap: "Conventional external modules resolving to mod.rs outside tests. Explicit path attributes and inline modules are not reported; unavailable generated modules remain read diagnostics",
        },
    },
    Lint {
        name: "clippy::self_named_module_files",
        status: Status::Partial {
            gap: "Conventional external .rs files with child modules in selected Cargo targets, including test targets. Roots, explicit path override files, inline modules, mod.rs, leaves and generated sources are excluded",
        },
    },
    Lint {
        name: "clippy::must_use_candidate",
        status: Status::Partial {
            gap: "Public functions and inherent methods reachable from the crate root. Macro output is missed; a parameter that could be changed or a mutable static silences",
        },
    },
    Lint {
        name: "clippy::needless_borrow",
        status: Status::Partial {
            gap: "Written call arguments, reference-typed let initializers, direct match arms in those contexts, shared tuple fields in typed lets, declared tuple parameters and Option::unwrap_or, shared borrows in inferred matches with an independent reference arm (including block tails and single unlabelled loop exits), field and callable-field access, and method receivers with proven built-in reference adjustments. Mutable field reborrows on Copy union members distinguish block copies from direct ManuallyDrop places. Generated expressions, pattern bindings, other union projections, other overloaded deref and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::needless_lifetimes",
        status: Status::Partial {
            gap: "Independent named lifetimes on direct input references and nested output references in written signatures, including unrelated where clauses and independent callable bounds in inputs and outputs. Single borrowed dyn trait paths require a resolved trait without lifetime parameters. Supports Box<Self> by value and references to Arc<Self> or Rc<Self> with method-local clippy::msrv of 1.81 or later. Other typed receivers, macros, other opaque return types, explicit lifetime coupling, ambiguous multiple-input outputs and fixes are excluded",
        },
    },
    Lint {
        name: "clippy::needless_pass_by_value",
        status: Status::Partial {
            gap: "Parameters of free functions and inherent methods bound by a plain name, including direct shared borrows in single-argument standard dbg! calls. Named and impl Trait inputs check reference implementations for plain inline bounds or one primitive or unit argument with an optional lifetime. Standard Borrow and RangeBounds are exempt. Dependent arguments, separate where bounds and patterns remain incomplete",
        },
    },
    Lint {
        name: "clippy::needless_update",
        status: Status::Partial {
            gap: "Written exhaustive struct updates with all fields resolved, including aliases and shorthand. Generated declarations, conditional fields, changed-only propagation from other files and fixes are unchecked",
        },
    },
    Lint {
        name: "clippy::panic",
        status: Status::Partial {
            gap: "Direct panic macros and standard panic_any path calls including same-file import aliases. Test builds distinguish ordinary root code from test functions and inline cfg(test) scopes. External modules retain a broad exemption. Compound cfg, indirect calls, cross-file aliases and generated calls are unchecked",
        },
    },
    Lint {
        name: "clippy::print_stderr",
        status: Status::Partial {
            gap: "Direct invocations only. Test exemptions follow the compilation mode",
        },
    },
    Lint {
        name: "clippy::print_stdout",
        status: Status::Partial {
            gap: "Direct invocations only. Test exemptions follow the compilation mode",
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
        name: "clippy::string_slice",
        status: Status::Partial {
            gap: "Direct range indexing of str, String and Cow<str>, including explicit borrows. Generated code, custom Index implementations and suggestions are unchecked",
        },
    },
    Lint {
        name: "clippy::too_many_arguments",
        status: Status::Partial {
            gap: "Direct Rust signatures only. Explicit ABIs, expansions and target-specific parameter selection remain partial",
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
        name: "clippy::wildcard_enum_match_arm",
        status: Status::Partial {
            gap: "Final unguarded catch-alls over resolved enums, excluding doc-hidden variants of foreign non-exhaustive enums. Complex subpatterns, configured arms and generated matches remain incomplete",
        },
    },
];

#[cfg(test)]
#[path = "tests/registry.rs"]
mod tests;
