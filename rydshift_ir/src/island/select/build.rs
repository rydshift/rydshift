//! What the build of an island is told: what is written into which module, and what every
//! export stands on.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeFrom;
use std::path::{Path, PathBuf};

use super::super::classification::handles::HandleHosting;
use super::super::classification::homes::{Alias, Place, Relay};
use super::super::classification::records::{Record, RecordKey, Writer};
use super::super::classification::{Candidate, Classification};
use super::super::manifest::{Hosted, Injection, IslandBuild, Position, Releasing, crate_key};
use super::super::shim::{
    Copied, Declaring, Exported, Released, entries_module, exports_module, payload_module,
    payloads_module, support_module, wire_module,
};
use crate::adt::Opaque;
use crate::backend::IslandHost;
use crate::call::TypeIdentity;
use crate::symbol::SymbolId;

/// An export of the island: its name, that of the function written for it, and what it reaches.
pub(super) struct Exporting<'classification> {
    pub(super) name: String,
    pub(super) function: String,
    pub(super) candidate: &'classification Candidate,
}

/// What is written into one module.
#[derive(Default)]
struct Written<'selection> {
    functions: Vec<Exported<'selection>>,
    released: Vec<Released<'selection>>,
}

impl<'selection> Written<'selection> {
    /// Every export written into the module.
    fn whole(&self) -> (&[Exported<'selection>], &[Released<'selection>]) {
        (&self.functions, &self.released)
    }

    /// Only the exports that let go of values the island holds.
    fn releasing(&self) -> (&[Exported<'selection>], &[Released<'selection>]) {
        (&[], &self.released)
    }
}

/// The source written into each of `modules`, of the exports `chosen` takes of what is written
/// there: the exports of a module whose source others have too are each relayed through a group
/// of modules of their own, numbered by `groups`.
fn written_modules<'selection>(
    classification: &Classification,
    modules: &BTreeMap<(&Place, &Relay), Written<'selection>>,
    chosen: for<'written> fn(
        &'written Written<'selection>,
    ) -> (
        &'written [Exported<'selection>],
        &'written [Released<'selection>],
    ),
    groups: &mut RangeFrom<usize>,
) -> Vec<Injection> {
    let mut injections = Vec::new();
    for ((place, relay), written) in modules {
        let (functions, released) = chosen(written);
        if functions.is_empty() && released.is_empty() {
            continue;
        }
        let group = groups.next().unwrap_or_default();
        let declaring = match place.position {
            Position::Block(_) => Declaring::block(),
            Position::Brace(_)
            | Position::After(_)
            | Position::End
            | Position::IslandValuesModule
            | Position::IslandValues
                if !relay.0.is_empty() =>
            {
                Declaring::copied(format!("__rydshift_copied_{group}"))
            }
            Position::Brace(_)
            | Position::After(_)
            | Position::End
            | Position::IslandValuesModule
            | Position::IslandValues => Declaring::named(),
        };
        injections.push(Injection {
            file: place.file.clone(),
            position: place.position,
            source: classification
                .renamed
                .applied(&exports_module(functions, released, &declaring)),
        });
        injections.extend(declaring.relays(relay, group));
    }
    injections
}

/// What every export of the crate stands on, written into its root module `root`: the support,
/// the wire, the table of the payloads of `io::Error` by `payloads`, the entries of the crate
/// `key` names.
fn root_modules(root: &Path, key: &str, payloads: &[TypeIdentity]) -> Vec<Injection> {
    [
        support_module(),
        wire_module(),
        payloads_module(payloads),
        entries_module(key),
    ]
    .into_iter()
    .map(|source| Injection {
        file: root.to_path_buf(),
        position: Position::End,
        source,
    })
    .collect()
}

/// The module of island values, written into the crate's root module `root`: its code names what
/// the exports of the crate's island functions declare, so it is written only beside those.
fn values_module(classification: &Classification, root: &Path) -> Vec<Injection> {
    let Some(module) = &classification.island_values else {
        return Vec::new();
    };
    std::iter::once(Injection {
        file: root.to_path_buf(),
        position: Position::IslandValuesModule,
        source: module.source.clone(),
    })
    .chain(module.homed.iter().cloned())
    .collect()
}

/// The records `crossing` reaches, and those their codecs reach in turn: those written into the
/// crate, and those written into each linked crate.
fn written_records<'selection>(
    classification: &'selection Classification,
    mut crossing: Vec<&'selection RecordKey>,
) -> (Vec<(SymbolId, Record)>, Vec<Hosted>) {
    let mut reached: BTreeSet<&RecordKey> = BTreeSet::new();
    while let Some(key) = crossing.pop() {
        if reached.insert(key)
            && let Some(record) = classification.records.get(key)
        {
            crossing.extend(&record.uses);
        }
    }
    let mut own = Vec::new();
    let mut hosted: BTreeMap<(&String, &PathBuf), Vec<(SymbolId, Record)>> = BTreeMap::new();
    for key in reached {
        let Some(record) = classification.records.get(key) else {
            continue;
        };
        let written = (key.symbol, record.clone());
        match &key.writer {
            Writer::Own => own.push(written),
            Writer::Linked { crate_name, root } => {
                hosted.entry((crate_name, root)).or_default().push(written);
            }
        }
    }
    let hosted = hosted
        .into_iter()
        .map(|((crate_name, root), records)| Hosted {
            crate_name: crate_name.clone(),
            root: root.clone(),
            records,
            tuples: classification.tuples.clone(),
        })
        .collect();
    (own, hosted)
}

/// The build of the island `islands` are exports of: an export for each beside the function
/// it reaches, the codec of each struct and enum that crosses beside its type, the export
/// that drops each value that stays in the island beside its type, and what those stand on
/// in the crate's root.
pub(super) fn build<'selection>(
    host: &IslandHost,
    classification: &'selection Classification,
    root: &Path,
    islands: &'selection [Exporting<'selection>],
    opaque: &'selection BTreeMap<SymbolId, Opaque>,
) -> IslandBuild {
    let session = &classification.session;
    let mut modules: BTreeMap<(&Place, &Relay), Written<'_>> = BTreeMap::new();
    let mut crossing: Vec<&RecordKey> = Vec::new();
    for Exporting {
        name,
        function,
        candidate,
    } in islands
    {
        modules
            .entry((&candidate.home.place, &candidate.home.relay))
            .or_default()
            .functions
            .push(Exported {
                export: name,
                function: function.clone(),
                crossing: &candidate.crossing,
                order: &candidate.order,
                home: &candidate.home,
                proxies: &candidate.proxies,
                lent_values: candidate.lent_values,
            });
        crossing.extend(&candidate.records);
    }
    let (records, hosted) = written_records(classification, crossing);
    let mut released = Vec::new();
    for (symbol, exports) in opaque {
        if let (Some(export), Some(Ok(handle))) =
            (&exports.drop, classification.handles.get(symbol))
            && let HandleHosting::Local {
                place,
                relay,
                lifetimes,
            } = &handle.hosting
        {
            released.push(export.clone());
            released.extend(exports.copy.clone());
            modules
                .entry((place, relay))
                .or_default()
                .released
                .push(Released {
                    export,
                    function: format!("drop_{}", symbol.index),
                    name: &handle.name,
                    lifetimes: *lifetimes,
                    copied: exports.copy.as_deref().map(|export| Copied {
                        export,
                        function: format!("copy_{}", symbol.index),
                    }),
                    pointer: handle.pointer,
                    instances: handle.instances.instances(),
                });
        }
    }
    let mut groups = 0_usize..;
    let mut injections = written_modules(classification, &modules, Written::whole, &mut groups);
    let mut releasing = written_modules(classification, &modules, Written::releasing, &mut groups);
    let aliases: BTreeSet<&Alias> = islands
        .iter()
        .flat_map(|export| &export.candidate.aliases)
        .collect();
    for (place, source) in aliases.into_iter().flat_map(Alias::written) {
        injections.push(Injection {
            file: place.file.clone(),
            position: place.position,
            source,
        });
    }
    injections.extend(classification.adapters.iter().cloned());
    // Each payload of an `io::Error` that crosses as its value is read, given back and let go of
    // beside its type's codec, and the crate's table names each.
    let mut payloads = Vec::new();
    for (symbol, identity) in &classification.payloads {
        if let Some((_, record)) = records.iter().find(|(written, _)| written == symbol) {
            payloads.push((*symbol, *identity));
            let group = groups.next().unwrap_or_default();
            let declaring = match record.place.position {
                Position::Block(_) => Declaring::block(),
                Position::Brace(_)
                | Position::After(_)
                | Position::End
                | Position::IslandValuesModule
                | Position::IslandValues
                    if !record.relay.0.is_empty() =>
                {
                    Declaring::copied(format!("__rydshift_payload_{identity}"))
                }
                Position::Brace(_)
                | Position::After(_)
                | Position::End
                | Position::IslandValuesModule
                | Position::IslandValues => Declaring::named(),
            };
            injections.push(Injection {
                file: record.place.file.clone(),
                position: record.place.position,
                source: classification
                    .renamed
                    .applied(&payload_module(record, *identity, &declaring)),
            });
            injections.extend(declaring.relays(&record.relay, group));
        }
    }
    let key = crate_key(session.unit, &session.identity);
    let identities: Vec<_> = payloads.iter().map(|(_, identity)| *identity).collect();
    injections.extend(root_modules(root, &key, &identities));
    injections.extend(values_module(classification, root));
    releasing.extend(root_modules(root, &key, &[]));
    // Whatever is set aside is compiled into the island, so one item with threads is enough
    // for every thread of it to share its memory.
    let threads = classification.runs_threads();
    IslandBuild {
        features: classification
            .island_values
            .iter()
            .flat_map(|module| module.features.iter().cloned())
            .collect(),
        target: if threads {
            host.threaded.clone()
        } else {
            host.target.clone()
        },
        threads,
        atomic_width: session.atomic_width,
        table_group: session.table_group,
        numbering: session.numbering.clone(),
        overflow_checks: session.overflow_checks,
        debug_assertions: session.debug_assertions,
        panics: session.panics,
        exports: islands
            .iter()
            .map(|export| export.name.clone())
            .chain(released)
            .collect(),
        releasing: Releasing {
            injections: releasing,
        },
        root: root.to_path_buf(),
        injections,
        tuples: classification.tuples.clone(),
        records,
        hosted,
        payloads,
        layouts: classification.layouts.clone(),
        foreign: classification.foreign.clone(),
        trampolines: classification.trampolines.clone(),
    }
}
