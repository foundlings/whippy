//! Necessary type evidence for experiments. No diagnostic is emitted here.
use ra_ap_hir::{BuiltinType, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SourceFile,
    ast::{self, ArithOp, BinaryOp, Expr, LiteralKind, UnaryOp},
};
use std::{
    path::{Path, PathBuf},
    io::{BufRead, Write},
};

pub fn probe(
    root: &Path,
    members: &[String],
    input: impl BufRead,
    out: &mut impl Write,
) -> anyhow::Result<()> {
    let root = root.canonicalize()?;
    let mut snapshot = crate::snapshot::Snapshot::load(&root, members)?;
    for line in input.lines() {
        let path: PathBuf = serde_json::from_str(&line?)?;
        let source = root.join(&path).canonicalize()?;
        anyhow::ensure!(source.starts_with(&root), "outside workspace");
        let digest = blake3::hash(&std::fs::read(source)?);
        serde_json::to_writer(&mut *out, &snapshot.infer(&path, digest)?)?;
        writeln!(out)?;
    }
    Ok(())
}

fn operand(expr: &Expr) -> Option<Expr> {
    if let Expr::BinExpr(bin) = expr {
        let op = bin.op_kind()?;
        if matches!(
            op,
            BinaryOp::ArithOp(
                ArithOp::Add | ArithOp::Sub | ArithOp::Mul | ArithOp::Div | ArithOp::Rem
            ) | BinaryOp::Assignment {
                op: Some(ArithOp::Add | ArithOp::Sub | ArithOp::Mul | ArithOp::Div | ArithOp::Rem)
            }
        ) {
            return bin.lhs();
        }
    }
    if let Expr::PrefixExpr(prefix) = expr
        && prefix.op_kind() == Some(UnaryOp::Neg)
    {
        return prefix.expr();
    }
    None
}

pub fn candidates(
    sema: &Semantics<'_, RootDatabase>,
    source: &SourceFile,
) -> Vec<(&'static str, u32)> {
    let mut output = Vec::new();
    for node in source.syntax().descendants() {
        let start = u32::from(node.text_range().start());
        if let Some(param) = ast::Param::cast(node.clone())
            && let Some(ty) = param.ty()
            && let Some(binding) = param.pat().and_then(|pat| sema.type_of_pat(&pat))
            && !binding.original.contains_unknown()
            && !binding.original.is_copy(sema.db)
            && !binding.original.is_reference()
        {
            output.push((
                "needless_pass_by_value",
                ty.syntax().text_range().start().into(),
            ));
        }
        let Some(expr) = Expr::cast(node) else {
            continue;
        };
        if let Some(left) = operand(&expr)
            && let Some(info) = sema.type_of_expr(&left)
            && info.original.is_int_or_uint()
        {
            output.push(("arithmetic_side_effects", start));
        }
        if let Expr::Literal(literal) = &expr {
            let Some(ty) = sema
                .type_of_expr(&expr)
                .and_then(|ty| ty.original.as_builtin())
            else {
                continue;
            };
            let default = match literal.kind() {
                LiteralKind::IntNumber(n) => n.suffix().is_none() && ty == BuiltinType::i32(),
                LiteralKind::FloatNumber(n) => n.suffix().is_none() && ty.is_f64(),
                LiteralKind::String(_)
                | LiteralKind::ByteString(_)
                | LiteralKind::CString(_)
                | LiteralKind::Char(_)
                | LiteralKind::Byte(_)
                | LiteralKind::Bool(_) => false,
            };
            if default {
                output.push(("default_numeric_fallback", start));
            }
        }
    }
    output
}
