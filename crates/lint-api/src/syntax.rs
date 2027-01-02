//! Borrowed syntax-query wire types for independent lint libraries.
use super::Status;

/// Opaque identity for a node in one host-owned syntax tree.
#[stabby::stabby]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NodeHandle {
    pub request: u64,
    pub index: u32,
}

/// Borrowed query capability. The host validates identity and callback lifetime.
#[stabby::stabby]
#[derive(Clone, Copy)]
pub struct SyntaxAccess {
    pub root: NodeHandle,
    pub query: extern "C" fn(NodeHandle) -> SyntaxRow,
}

/// One syntax node's status, kind, byte range and sibling links.
#[stabby::stabby]
#[derive(Clone, Copy)]
pub struct SyntaxRow {
    pub status: Status,
    pub kind: [u8; 64],
    pub start: u32,
    pub end: u32,
    pub token: u8,
    pub first_child: NodeHandle,
    pub next_sibling: NodeHandle,
}

impl SyntaxRow {
    /// Return a known syntax kind, rejecting malformed or unknown wire values.
    pub fn kind_name(&self) -> Result<&str, Status> {
        if self.status != Status::Ok {
            return Err(self.status);
        }
        let end = self
            .kind
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(self.kind.len());
        if end == 0 || end == self.kind.len() {
            return Err(Status::Invalid);
        }
        if self
            .kind
            .get(end..)
            .ok_or(Status::Invalid)?
            .iter()
            .any(|byte| *byte != 0)
        {
            return Err(Status::Invalid);
        }
        let name = std::str::from_utf8(self.kind.get(..end).ok_or(Status::Invalid)?)
            .map_err(|_cause| Status::Invalid)?;
        if !known_syntax_kind(name) {
            return Err(Status::Unsupported);
        }
        Ok(name)
    }

    /// Return this node's source slice after validating its half-open UTF-8 range.
    pub fn text<'a>(&self, source: &'a str) -> Result<&'a str, Status> {
        if self.status != Status::Ok {
            return Err(self.status);
        }
        let start = usize::try_from(self.start).map_err(|_cause| Status::Invalid)?;
        let end = usize::try_from(self.end).map_err(|_cause| Status::Invalid)?;
        source.get(start..end).ok_or(Status::Invalid)
    }
}

fn known_syntax_kind(name: &str) -> bool {
    NAMES.binary_search(&name).is_ok()
}

// Syntax v1 vocabulary from ra_ap_parser 0.0.373. Wire names are
// independent of numeric discriminants. The host checks all parser kinds.
const NAMES: &[&str] = &[
    "ABI",
    "ABSTRACT_KW",
    "AMP",
    "AMP2",
    "AMPEQ",
    "ARG_LIST",
    "ARRAY_EXPR",
    "ARRAY_TYPE",
    "ASM_CLOBBER_ABI",
    "ASM_CONST",
    "ASM_DIR_SPEC",
    "ASM_EXPR",
    "ASM_KW",
    "ASM_LABEL",
    "ASM_OPERAND_EXPR",
    "ASM_OPERAND_NAMED",
    "ASM_OPTION",
    "ASM_OPTIONS",
    "ASM_REG_OPERAND",
    "ASM_REG_SPEC",
    "ASM_SYM",
    "ASSOC_ITEM_LIST",
    "ASSOC_TYPE_ARG",
    "ASYNC_KW",
    "AS_KW",
    "AT",
    "ATTR",
    "ATT_SYNTAX_KW",
    "AUTO_KW",
    "AWAIT_EXPR",
    "AWAIT_KW",
    "BANG",
    "BECOME_EXPR",
    "BECOME_KW",
    "BIKESHED_KW",
    "BIN_EXPR",
    "BLOCK_EXPR",
    "BOX_KW",
    "BOX_PAT",
    "BREAK_EXPR",
    "BREAK_KW",
    "BUILTIN_KW",
    "BYTE",
    "BYTE_STRING",
    "CALL_EXPR",
    "CARET",
    "CARETEQ",
    "CAST_EXPR",
    "CFG_ATOM",
    "CFG_ATTR_KW",
    "CFG_ATTR_META",
    "CFG_COMPOSITE",
    "CFG_KW",
    "CFG_META",
    "CFG_PRED_EXPR",
    "CFG_PRED_PAT",
    "CHAR",
    "CLOBBER_ABI_KW",
    "CLOSURE_EXPR",
    "COLON",
    "COLON2",
    "COMMA",
    "COMMENT",
    "CONST",
    "CONST_ARG",
    "CONST_BLOCK_PAT",
    "CONST_KW",
    "CONST_PARAM",
    "CONTINUE_EXPR",
    "CONTINUE_KW",
    "CRATE_KW",
    "C_STRING",
    "DEFAULT_KW",
    "DEREF_KW",
    "DEREF_PAT",
    "DOC_COMMENT",
    "DOLLAR",
    "DOT",
    "DOT2",
    "DOT2EQ",
    "DOT3",
    "DO_KW",
    "DYN_KW",
    "DYN_TRAIT_TYPE",
    "ELSE_KW",
    "ENUM",
    "ENUM_KW",
    "EQ",
    "EQ2",
    "EXPR_STMT",
    "EXTERN_BLOCK",
    "EXTERN_CRATE",
    "EXTERN_ITEM_LIST",
    "EXTERN_KW",
    "FALSE_KW",
    "FAT_ARROW",
    "FIELD_EXPR",
    "FINAL_KW",
    "FLOAT_NUMBER",
    "FN",
    "FN_KW",
    "FN_PTR_TYPE",
    "FORMAT_ARGS_ARG",
    "FORMAT_ARGS_EXPR",
    "FORMAT_ARGS_KW",
    "FOR_BINDER",
    "FOR_EXPR",
    "FOR_KW",
    "FOR_TYPE",
    "FRONTMATTER",
    "GENERIC_ARG_LIST",
    "GENERIC_PARAM_LIST",
    "GEN_KW",
    "GLOBAL_ASM_KW",
    "GTEQ",
    "IDENT",
    "IDENT_PAT",
    "IF_EXPR",
    "IF_KW",
    "IMPL",
    "IMPL_KW",
    "IMPL_RESTRICTION",
    "IMPL_TRAIT_TYPE",
    "INCLUDE_BYTES_EXPR",
    "INCLUDE_BYTES_KW",
    "INDEX_EXPR",
    "INFER_TYPE",
    "INLATEOUT_KW",
    "INNER_DOC_COMMENT",
    "INOUT_KW",
    "INT_NUMBER",
    "IN_KW",
    "IS_KW",
    "ITEM_LIST",
    "KEY_VALUE_META",
    "LABEL",
    "LABEL_KW",
    "LATEOUT_KW",
    "LET_ELSE",
    "LET_EXPR",
    "LET_KW",
    "LET_STMT",
    "LIFETIME",
    "LIFETIME_ARG",
    "LIFETIME_IDENT",
    "LIFETIME_PARAM",
    "LITERAL",
    "LITERAL_PAT",
    "LOOP_EXPR",
    "LOOP_KW",
    "LTEQ",
    "L_ANGLE",
    "L_BRACK",
    "L_CURLY",
    "L_PAREN",
    "MACRO_CALL",
    "MACRO_DEF",
    "MACRO_EXPR",
    "MACRO_ITEMS",
    "MACRO_KW",
    "MACRO_PAT",
    "MACRO_RULES",
    "MACRO_RULES_KW",
    "MACRO_STMTS",
    "MACRO_TYPE",
    "MATCH_ARM",
    "MATCH_ARM_LIST",
    "MATCH_EXPR",
    "MATCH_GUARD",
    "MATCH_KW",
    "MAY_UNWIND_KW",
    "METHOD_CALL_EXPR",
    "MINUS",
    "MINUSEQ",
    "MODULE",
    "MOD_KW",
    "MOVE_KW",
    "MUT_KW",
    "MUT_RESTRICTION",
    "NAKED_ASM_KW",
    "NAME",
    "NAME_REF",
    "NEQ",
    "NEVER_TYPE",
    "NEWLINE",
    "NOMEM_KW",
    "NORETURN_KW",
    "NOSTACK_KW",
    "NOT_NULL",
    "NULL_KW",
    "OFFSET_OF_EXPR",
    "OFFSET_OF_KW",
    "OPTIONS_KW",
    "OR_PAT",
    "OUTER_DOC_COMMENT",
    "OUT_KW",
    "OVERRIDE_KW",
    "PARAM",
    "PARAM_LIST",
    "PARENTHESIZED_ARG_LIST",
    "PAREN_EXPR",
    "PAREN_PAT",
    "PAREN_TYPE",
    "PATH",
    "PATH_EXPR",
    "PATH_META",
    "PATH_PAT",
    "PATH_SEGMENT",
    "PATH_TYPE",
    "PATTERN_TYPE",
    "PATTERN_TYPE_KW",
    "PERCENT",
    "PERCENTEQ",
    "PIPE",
    "PIPE2",
    "PIPEEQ",
    "PLUS",
    "PLUSEQ",
    "POUND",
    "PREFIX_EXPR",
    "PRESERVES_FLAGS_KW",
    "PRIV_KW",
    "PTR_TYPE",
    "PUB_KW",
    "PURE_KW",
    "QUESTION",
    "RANGE_EXPR",
    "RANGE_PAT",
    "RAW_KW",
    "READONLY_KW",
    "RECORD_EXPR",
    "RECORD_EXPR_FIELD",
    "RECORD_EXPR_FIELD_LIST",
    "RECORD_FIELD",
    "RECORD_FIELD_LIST",
    "RECORD_PAT",
    "RECORD_PAT_FIELD",
    "RECORD_PAT_FIELD_LIST",
    "REF_EXPR",
    "REF_KW",
    "REF_PAT",
    "REF_TYPE",
    "RENAME",
    "REST_PAT",
    "RETURN_EXPR",
    "RETURN_KW",
    "RETURN_TYPE_SYNTAX",
    "RET_TYPE",
    "R_ANGLE",
    "R_BRACK",
    "R_CURLY",
    "R_PAREN",
    "SAFE_KW",
    "SELF_KW",
    "SELF_PARAM",
    "SELF_TYPE_KW",
    "SEMICOLON",
    "SHEBANG",
    "SHL",
    "SHLEQ",
    "SHR",
    "SHREQ",
    "SLASH",
    "SLASHEQ",
    "SLICE_PAT",
    "SLICE_TYPE",
    "SOURCE_FILE",
    "STAR",
    "STAREQ",
    "STATIC",
    "STATIC_KW",
    "STMT_LIST",
    "STRING",
    "STRUCT",
    "STRUCT_KW",
    "SUPER_KW",
    "SYM_KW",
    "THIN_ARROW",
    "TILDE",
    "TOKEN_TREE",
    "TOKEN_TREE_META",
    "TRAIT",
    "TRAIT_KW",
    "TRUE_KW",
    "TRY_BLOCK_MODIFIER",
    "TRY_EXPR",
    "TRY_KW",
    "TUPLE_EXPR",
    "TUPLE_FIELD",
    "TUPLE_FIELD_LIST",
    "TUPLE_PAT",
    "TUPLE_STRUCT_PAT",
    "TUPLE_TYPE",
    "TYPEOF_KW",
    "TYPE_ALIAS",
    "TYPE_ANCHOR",
    "TYPE_ARG",
    "TYPE_BOUND",
    "TYPE_BOUND_LIST",
    "TYPE_KW",
    "TYPE_PARAM",
    "UNDERSCORE",
    "UNDERSCORE_EXPR",
    "UNION",
    "UNION_KW",
    "UNSAFE_KW",
    "UNSAFE_META",
    "UNSIZED_KW",
    "USE",
    "USE_BOUND_GENERIC_ARGS",
    "USE_KW",
    "USE_TREE",
    "USE_TREE_LIST",
    "VARIANT",
    "VARIANT_LIST",
    "VIRTUAL_KW",
    "VISIBILITY",
    "VISIBILITY_INNER",
    "WHERE_CLAUSE",
    "WHERE_KW",
    "WHERE_PRED",
    "WHILE_EXPR",
    "WHILE_KW",
    "WHITESPACE",
    "WILDCARD_PAT",
    "YEET_EXPR",
    "YEET_KW",
    "YIELD_EXPR",
    "YIELD_KW",
];

#[cfg(test)]
#[allow(
    clippy::indexing_slicing,
    reason = "Fixture names fit and one byte is deliberately damaged"
)]
mod controls {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )]

    use super::{NodeHandle, Status, SyntaxRow};

    fn row(name: &str, start: u32, end: u32) -> SyntaxRow {
        let mut kind = [0; 64];
        kind[..name.len()].copy_from_slice(name.as_bytes());
        SyntaxRow {
            status: Status::Ok,
            kind,
            start,
            end,
            token: 1,
            first_child: NodeHandle {
                request: 1,
                index: u32::MAX,
            },
            next_sibling: NodeHandle {
                request: 1,
                index: u32::MAX,
            },
        }
    }

    #[test]
    fn syntax_row_rejects_invalid_ranges_and_utf8_boundaries() {
        let source = "aéz";
        let reversed = row("IDENT", 3, 1);
        assert_eq!(reversed.text(source), Err(Status::Invalid));
        let split_character = row("IDENT", 2, 3);
        assert_eq!(split_character.text(source), Err(Status::Invalid));
        let outside = row("IDENT", 0, 5);
        assert_eq!(outside.text(source), Err(Status::Invalid));
    }

    #[test]
    fn syntax_row_rejects_unknown_or_malformed_kind() {
        let unknown = row("NOT_A_RUST_KIND", 0, 1);
        assert_eq!(unknown.kind_name(), Err(Status::Unsupported));
        let mut malformed = row("IDENT", 0, 1);
        malformed.kind[0] = 0xff;
        assert_eq!(malformed.kind_name(), Err(Status::Invalid));
        let mut unterminated = row("IDENT", 0, 1);
        unterminated.kind.fill(b'A');
        assert_eq!(unterminated.kind_name(), Err(Status::Invalid));
    }

    #[test]
    fn syntax_row_accepts_common_ast_and_punctuation_kinds() {
        assert_eq!(row("BIN_EXPR", 0, 0).kind_name(), Ok("BIN_EXPR"));
        assert_eq!(row("L_PAREN", 0, 0).kind_name(), Ok("L_PAREN"));
    }

    #[test]
    fn syntax_row_propagates_non_ok_status_before_reading_fields() {
        let mut failed = row("IDENT", 0, 1);
        failed.status = Status::Expired;
        assert_eq!(failed.kind_name(), Err(Status::Expired));
        assert_eq!(failed.text("x"), Err(Status::Expired));
    }
}
