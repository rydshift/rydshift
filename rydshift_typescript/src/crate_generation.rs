//! A crate generated whole: its modules, generated again while a generation refuses pointers to
//! places held by value whose addresses the crate reads, with shared references to their types
//! then addressed (`rydshift_ir::places::Addressed`), and the files beside them.

use std::cell::RefCell;
use std::path::PathBuf;

use oxc_allocator::Allocator;
use rydshift_ir::Crate;
use rydshift_ir::backend::{Diagnostics, GeneratedCrate, Items, OutputFile};
use rydshift_ir::places::{
    Addressed, Addresses, Asked, BoxedAlike, CrateAddresses, ParameterInstances, boxed_pointer,
};
use rydshift_ir::plugin::{Islands, Kept};
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::decisions::{ItemDecisions, TsProgram};
use super::host::worker_modules;
use super::index::CrateIndex;
use super::island::{has_island, island_loader};
use super::kernels::KernelUse;
use super::naming::Naming;
use super::paths::module_file;
use super::types::boxed::boxed_mutable_reference;
use super::{CrateContext, TsCodegen, expressions, host, std_locations, tabled_layouts};

/// What a crate is generated from, once lowered.
pub(super) struct Lowered<'ir> {
    pub krate: &'ir Crate,
    pub program: &'ir TsProgram,
    pub decisions: &'ir ItemDecisions,
    pub naming: &'ir Naming,
    pub index: &'ir CrateIndex<'ir>,
    pub items: &'ir Items,
    pub islands: Islands,
    /// Where the crate's island goes, read before it was lowered.
    pub island_file: PathBuf,
}

/// The files of `lowered`, what generating them reports through `diagnostics`.
pub(super) fn generated(
    lowered: &Lowered<'_>,
    diagnostics: &dyn Diagnostics,
) -> Result<GeneratedCrate, String> {
    // What the crates it links address, its code hands and takes addressed as they do.
    let mut addressed = CrateAddresses::of(lowered.krate);
    let instances = ParameterInstances::of(lowered.krate)?;
    let boxes = BoxedAlike::of(lowered.krate)?;
    // A reference to what a linked crate reads the address of may reach that reading.
    let mut read = addressed.read_elsewhere();
    loop {
        addressed = celled(addressed, &boxes, lowered.index);
        let kept = Kept::default();
        let context = CrateContext {
            krate: lowered.krate,
            program: lowered.program,
            decisions: lowered.decisions,
            naming: lowered.naming,
            index: lowered.index,
            diagnostics: &kept,
            items: lowered.items,
            function_values: host::functions::crate_function_values(
                lowered.index,
                lowered.krate,
                lowered.items,
            ),
            kernels: KernelUse::new(lowered.islands),
            addresses: RefCell::new(
                Addresses::of(addressed.own().set(), std::mem::take(&mut read))
                    .with_instances(&instances),
            ),
            addressed: &addressed,
        };
        let files = modules(&context);
        context.addresses.borrow_mut().instance(&instances);
        let refused = context.addresses.borrow().refused();
        let changed = context.addresses.borrow().kept();
        if let Some(grown) = addressed.grown(refused, changed) {
            // What this one read is read still, though the reading is placed in the next.
            read = context.addresses.borrow().reads().to_vec();
            drop(context);
            addressed = grown;
            continue;
        }
        let unnamed = context.addresses.borrow().unnamed();
        let generated = beside(&context, files, lowered.island_file.clone());
        drop(context);
        kept.replay(diagnostics);
        return generated.map(|generated| GeneratedCrate {
            addressed: addressed.own().set().clone(),
            asked: addressed.own().asked().with_made(unnamed),
            ..generated
        });
    }
}

/// `addressed` with a cell for each box whose address the crate reads and whose value TypeScript
/// holds by value, for each of such a value that another crate may hold, and for every box held as
/// one of those is.
fn celled(addressed: CrateAddresses, boxes: &BoxedAlike, index: &CrateIndex<'_>) -> CrateAddresses {
    let own = addressed.own();
    let asked = |held: &Type| {
        let boxed = Type::Std(StdType::Box, vec![held.clone()].into());
        own.cells_box(held) || own.holds(&boxed) || boxes.exposes(held)
    };
    let by_value = |held: &Type| {
        match held {
        // A linked crate that holds a box of its parameter as a cell does so at any type.
        Type::Parameter(_) | Type::Projection { .. } => own.cells_box(held),
        Type::Unit | Type::Str | Type::Slice(_) | Type::TraitObject(_) => false,
        Type::Never
        | Type::Bool
        | Type::Char
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => {
            boxed_mutable_reference(held, index)
                || boxed_pointer(held).is_some_and(
                    |pointer| matches!(pointer, Type::Std(_, parts) if parts.first().is_some_and(|part| own.cells_box(part))),
                )
        }
    }
    };
    let cells = boxes.held_as(asked, by_value);
    let grows = cells.iter().any(|held| !own.set().cells_box(held));
    let grown = addressed.with_cells(cells);
    // A box of a box that is a cell holds it by value, so it may be one in turn.
    if grows {
        celled(grown, boxes, index)
    } else {
        grown
    }
}

/// The file of each module of the crate that holds an item generated.
fn modules(context: &CrateContext<'_>) -> Vec<OutputFile> {
    let items = context.items;
    context
        .krate
        .modules
        .iter()
        .filter(|module| {
            module
                .items
                .iter()
                .any(|item| items.includes(item.symbol()))
                || matches!(items, Items::All)
        })
        .filter_map(|module| {
            let allocator = Allocator::default();
            let codegen = TsCodegen::new(context, module, &allocator);
            let program = codegen.generate_module();
            // A module with something that could not be generated gets no file.
            (!codegen.failed.get()).then(|| OutputFile {
                path: module_file(context.krate, module),
                code: oxc_codegen::Codegen::new().build(&program).code,
            })
        })
        .collect()
}

/// The crate of the modules' `files`, with the files written beside them.
fn beside(
    context: &CrateContext<'_>,
    mut files: Vec<OutputFile>,
    island_file: PathBuf,
) -> Result<GeneratedCrate, String> {
    let krate = context.krate;
    context.addresses.borrow().check(
        (krate, context.addressed.own().set()),
        context.diagnostics,
        expressions::place_addresses::UNPLACED,
    )?;
    if has_island(krate) {
        files.push(island_loader(krate, context.program));
    }
    let tabled = tabled_layouts::tabled_layouts_module(context);
    files.extend(std_locations::std_locations_module(
        krate,
        context.program,
        tabled.is_some(),
    )?);
    files.extend(tabled);
    files.extend(worker_modules(context));
    files.extend(host::functions::registrations_module(context));
    context.kernels.note_ported(context.diagnostics);
    Ok(GeneratedCrate {
        files,
        island_file,
        addressed: Addressed::default(),
        asked: Asked::default(),
    })
}
