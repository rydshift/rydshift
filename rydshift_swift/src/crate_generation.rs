//! A crate's generation: its modules, generated again with the types whose shared references
//! keep their places (`rydshift_ir::places::CrateAddresses`) until a generation refuses none, then
//! the files beside them.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::PathBuf;

use rustc_hash::FxHashMap;
use rydshift_ir::Crate;
use rydshift_ir::backend::{Diagnostics, GeneratedCrate, Items, OutputFile};
use rydshift_ir::decisions::Decided;
use rydshift_ir::host::swift::isolation::MainActorItems;
use rydshift_ir::places::{Addresses, CrateAddresses, ParameterInstances};
use rydshift_ir::plugin::Kept;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::translation::Panics;

use crate::decisions::SwiftProgram;
use crate::index::CrateIndex;
use crate::{CrateContext, SwiftCodegen, assigned, body, island, nothrow, paths, reexports};

/// The files of `krate`, what generating them reports through `diagnostics`.
pub(crate) fn generated(
    krate: &Crate,
    diagnostics: &dyn Diagnostics,
    items: &Items,
) -> Result<GeneratedCrate, String> {
    let program = SwiftProgram::of(&krate.program)?;
    let changes = assigned::changed_locals(krate, items);
    let index = CrateIndex::of(krate)?;
    let main_actor = MainActorItems::of(krate)?;
    let decisions: FxHashMap<SymbolId, &Decided> = krate.decisions.items().collect();
    let nothrow = nothrow::infer(krate, &index, &decisions, items);
    let mut addressed = CrateAddresses::of(krate);
    let instances = ParameterInstances::of(krate)?;
    // A reference to what a linked crate reads the address of may reach that reading.
    let mut read = addressed.read_elsewhere();
    // The crate is generated again with shared references to what a generation refused
    // pointers to places it cannot name of addressed, until it refuses none.
    let (mut files, kept, unnamed) = loop {
        let kept = Kept::default();
        let context = CrateContext {
            program,
            krate,
            index: &index,
            diagnostics: &kept,
            items,
            changes: &changes,
            main_actor: &main_actor,
            decisions: decisions.clone(),
            nothrow: nothrow.clone(),
            addresses: RefCell::new(
                Addresses::of(addressed.own().set(), std::mem::take(&mut read))
                    .with_instances(&instances),
            ),
            addressed: &addressed,
        };
        let files = generated_modules(&context, krate, items);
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
        context.addresses.borrow().check(
            (krate, addressed.own().set()),
            &kept,
            body::place_addresses::UNPLACED,
        )?;
        let unnamed = context.addresses.borrow().unnamed();
        break (files, kept, unnamed);
    };
    kept.replay(diagnostics);
    files.extend(island::header::header_files(krate)?);
    // A program that aborts on a panic links the runtime written for it, which its output
    // names for what builds it.
    match krate.program.panics {
        Panics::Throw => {}
        Panics::Abort | Panics::ImmediateAbort => files.push(OutputFile {
            path: PathBuf::from(paths::RUNTIME_FILE),
            code: format!("{}\n", paths::ABORTING_RUNTIME),
        }),
    }
    Ok(GeneratedCrate {
        files,
        island_file: paths::island_file(krate),
        addressed: addressed.own().set().clone(),
        asked: addressed.own().asked().with_made(unnamed),
    })
}

/// The file of each module of the crate that holds an item generated, and of each module above
/// one.
fn generated_modules(context: &CrateContext<'_>, krate: &Crate, items: &Items) -> Vec<OutputFile> {
    let reached: Vec<&Vec<String>> = krate
        .modules
        .iter()
        .filter(|module| {
            matches!(items, Items::All)
                || module
                    .items
                    .iter()
                    .any(|item| items.includes(item.symbol()))
        })
        .map(|module| &module.path)
        .collect();
    // A module's file declares it in its parent, so each module above one generated is
    // generated too, empty where nothing of it is reached.
    let declared: BTreeSet<&[String]> = reached
        .iter()
        .flat_map(|path| (0..=path.len()).filter_map(|length| path.get(..length)))
        .collect();
    krate
        .modules
        .iter()
        .filter(|module| declared.contains(module.path.as_slice()))
        .filter(|module| !reexports::is_within_another_path(krate, &module.path))
        .filter_map(|module| SwiftCodegen::new(context, module).generate())
        .collect()
}
