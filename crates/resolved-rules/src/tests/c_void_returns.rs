use super::Site;
use ra_ap_syntax::{AstNode, Edition, ast, SourceFile};

#[test]
fn retains_written_return_paths_and_excludes_associated_and_pointer_types()
-> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        r#"
use core::ffi::c_void as Opaque;
extern "C" fn free() -> Opaque { loop {} }
unsafe extern "C" { fn foreign() -> Opaque; }
type Callback = extern "C" fn() -> Opaque;
type Alias = Opaque;
fn aliased() -> Alias { loop {} }
fn pointer() -> *mut Opaque { loop {} }
fn borrowed() -> & 'static Opaque { loop {} }
trait Contract { fn associated() -> Opaque; }
struct Local;
impl Local { fn method() -> Opaque { loop {} } }
"#,
        Edition::CURRENT,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect();
    if sites.len() != 4 {
        return Err("expected free, foreign, function-pointer and alias return paths");
    }
    let paths: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::PathType::cast)
        .filter_map(|path| Site::lower(path.syntax()))
        .collect();
    if paths.len() != 4 {
        return Err("path-based lowering disagreed with syntax traversal");
    }
    Ok(())
}
