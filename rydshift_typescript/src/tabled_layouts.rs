//! The program's table of the layouts generic code is handed from it (`ArgumentLayout::Tabled`):
//! a module of its own, which the module of panic locations imports first, as the program's
//! crate sets the table it runs with.

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use oxc_span::{SPAN, SourceType};
use rydshift_ir::backend::OutputFile;

use super::paths::tabled_layouts_file;
use super::std_locations::has_std_locations;
use super::{CrateContext, TsCodegen};

/// Whether the crate sets the table: the program's crate, where any instance is laid out in it
/// or has its codec there.
pub(super) fn has_tabled_layouts(context: &CrateContext<'_>) -> bool {
    has_std_locations(context.krate)
        && context
            .krate
            .composed_identities
            .iter()
            .any(|entry| entry.layout.is_some() || entry.codec.is_some())
}

/// The module that sets the table, where the crate sets one.
pub(super) fn tabled_layouts_module(context: &CrateContext<'_>) -> Option<OutputFile> {
    if !has_tabled_layouts(context) {
        return None;
    }
    let krate = context.krate;
    // Any item's span reports what cannot be written, in the module that declares it.
    let (module, span) = krate.modules.iter().find_map(|module| {
        module
            .items
            .iter()
            .find_map(|item| krate.symbols.get(item.symbol()))
            .map(|symbol| (module, symbol.span))
    })?;
    let allocator = Allocator::default();
    let codegen = TsCodegen::new(context, module, &allocator);
    let set = codegen.set_tabled_layouts(&krate.composed_identities, span)?;
    let codecs = codegen.set_tabled_codecs(&krate.composed_identities, span);
    let js = &codegen.js;
    let mut statements = codegen.import_statements();
    statements.extend(codegen.gathered_declarations());
    statements.push(js.expr_stmt(set));
    statements.push(js.expr_stmt(codecs));
    let program = Program::new(
        SPAN,
        SourceType::ts(),
        "",
        [],
        None,
        [],
        js.vec(statements),
        js,
    );
    (!codegen.failed.get()).then(|| OutputFile {
        path: tabled_layouts_file(krate),
        code: oxc_codegen::Codegen::new().build(&program).code,
    })
}
