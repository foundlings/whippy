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
        let end = self.kind.iter().position(|byte| *byte == 0).unwrap_or(self.kind.len());
        if end == 0 || end == self.kind.len() {
            return Err(Status::Invalid);
        }
        if self.kind[end..].iter().any(|byte| *byte != 0) {
            return Err(Status::Invalid);
        }
        let name = std::str::from_utf8(&self.kind[..end]).map_err(|_cause| Status::Invalid)?;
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
    matches!(name,
        "ABI" | "ABSTRACT_KW" | "AMP" | "AMP_EQ" | "AND2",
        "ARG_LIST" | "ARRAY_EXPR" | "ARRAY_TYPE" | "ASM" | "ASM_OPERAND",
        "ASSOC_ITEM_LIST" | "ASYNC_BLOCK_EXPR" | "ASYNC_KW" | "AS_KW" | "AT",
        "ATTR" | "ATTRS" | "ATTR_INPUT" | "AUTO_KW" | "AWAIT_EXPR",
        "AWAIT_KW" | "BACKTICK" | "BANG" | "BECOME_KW" | "BIN_EXPR",
        "BLOCK" | "BLOCK_EXPR" | "BOX_KW" | "BREAK_EXPR" | "BREAK_KW",
        "BYTE" | "BYTE_STRING" | "CALL_EXPR" | "CARET" | "CARET_EQ",
        "CAST_EXPR" | "CFG_ATTR_META" | "CHAR" | "CLOSURE_EXPR" | "COLON",
        "COLON2" | "COMMA" | "COMMENT" | "CONST" | "CONST_ARG",
        "CONST_KW" | "CONST_PARAM" | "CONTINUE_EXPR" | "CONTINUE_KW" | "CRATE_KW",
        "C_STRING" | "DEFAULT_KW" | "DEREF_EXPR" | "DOC_COMMENT" | "DOLLAR",
        "DOLLAR_CRATE" | "DOT" | "DOT2" | "DOT3" | "DO_KW",
        "DYN_TRAIT_TYPE" | "ELSE_KW" | "ENUM" | "ENUM_KW" | "EQ",
        "EQ2" | "ERROR" | "EXPR_STMT" | "EXTERN_BLOCK" | "EXTERN_CRATE",
        "EXTERN_ITEM_LIST" | "EXTERN_KW" | "FALSE_KW" | "FAT_ARROW" | "FIELD_EXPR",
        "FIELD_LIST" | "FIELD_PAT" | "FINAL_KW" | "FLOAT_NUMBER" | "FN",
        "FN_KW" | "FN_PTR" | "FOR_EXPR" | "FOR_KW" | "FOR_TYPE",
        "GENERIC_ARG" | "GENERIC_ARG_LIST" | "GENERIC_PARAM" | "GENERIC_PARAM_LIST" | "GEN_KW",
        "GTEQ" | "IDENT" | "IDENT_PAT" | "IF_EXPR" | "IF_KW",
        "IMPL" | "IMPL_KW" | "IMPL_TRAIT_TYPE" | "INDEX_EXPR" | "INFER_TYPE",
        "INT_NUMBER" | "IN_KW" | "ITEM_LIST" | "LET_EXPR" | "LET_KW",
        "LET_STMT" | "LIFETIME_IDENT" | "LITERAL" | "LITERAL_EXPR" | "LOOP_EXPR",
        "LOOP_KW" | "LTEQ" | "L_ANGLE" | "L_BRACE" | "L_BRACK",
        "L_CURLY" | "L_PAREN" | "MACRO_CALL" | "MACRO_DEF" | "MACRO_KW",
        "MACRO_RULES" | "MACRO_TYPE" | "MATCH_ARM" | "MATCH_ARM_LIST" | "MATCH_EXPR",
        "MATCH_KW" | "META" | "META_ITEM" | "METHOD_CALL_EXPR" | "MINUS",
        "MINUS_EQ" | "MODULE" | "MOD_KW" | "MOVE_KW" | "MUT_KW",
        "NAME" | "NAME_REF" | "NEQ" | "NEVER_TYPE" | "OF_KW",
        "OR2" | "OVERRIDE_KW" | "PARAM" | "PARAM_LIST" | "PAREN_EXPR",
        "PATH" | "PATH_EXPR" | "PATH_PAT" | "PATH_SEGMENT" | "PATH_TYPE",
        "PERCENT" | "PERCENT_EQ" | "PIPE" | "PIPE2" | "PIPE_EQ",
        "PLUS" | "PLUS_EQ" | "POUND" | "PREFIX_EXPR" | "PRIV_KW",
        "PTR_TYPE" | "PUB_KW" | "QUESTION" | "QUOTE" | "RANGE_EXPR",
        "RAW_BYTE_STRING" | "RAW_STRING" | "RECORD_EXPR" | "RECORD_EXPR_FIELD" | "RECORD_EXPR_FIELD_LIST",
        "RECORD_FIELD" | "RECORD_PAT" | "REF_EXPR" | "REF_KW" | "REF_PAT",
        "REF_TYPE" | "REST_PAT" | "RETURN_EXPR" | "RETURN_KW" | "RET_TYPE",
        "R_ANGLE" | "R_BRACE" | "R_BRACK" | "R_CURLY" | "R_PAREN",
        "SELF_KW" | "SEMICOLON" | "SHEBANG" | "SHL" | "SHL_EQ",
        "SHR" | "SHR_EQ" | "SLASH" | "SLASH_EQ" | "SLICE_PAT",
        "SLICE_TYPE" | "SOURCE_FILE" | "STAR" | "STAR_EQ" | "STATIC",
        "STATIC_KW" | "STMT_LIST" | "STRING" | "STRUCT" | "STRUCT_EXPR",
        "STRUCT_KW" | "SUPER_KW" | "THEN_KW" | "THIN_ARROW" | "TILDE",
        "TOKEN_TREE" | "TOKEN_TREE_EXPR" | "TRAIT" | "TRAIT_KW" | "TRUE_KW",
        "TRY_EXPR" | "TRY_KW" | "TUPLE_EXPR" | "TUPLE_FIELD" | "TUPLE_PAT",
        "TUPLE_STRUCT" | "TUPLE_STRUCT_PAT" | "TUPLE_TYPE" | "TYPEOF_KW" | "TYPE_ALIAS",
        "TYPE_KW" | "TYPE_REF" | "UNDERSCORE" | "UNION" | "UNION_KW",
        "UNSAFE_KW" | "UNSIZED_KW" | "USE" | "USE_KW" | "USE_TREE",
        "USE_TREE_LIST" | "VARIANT" | "VIRTUAL_KW" | "VISIBILITY" | "WHERE_CLAUSE",
        "WHERE_KW" | "WHERE_PRED" | "WHILE_EXPR" | "WHILE_KW" | "WHITESPACE",
        "WILDCARD_PAT" | "YIELD_EXPR" | "YIELD_KW",
    )
}


#[cfg(test)]
mod controls {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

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
            first_child: NodeHandle { request: 1, index: u32::MAX },
            next_sibling: NodeHandle { request: 1, index: u32::MAX },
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
