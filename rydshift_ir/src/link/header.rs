//! Positional binary header for a kept library, avoiding `#[serde(flatten)]` so non-self-describing
//! binary codecs can encode and decode library headers directly.

use std::rc::Rc;

use serde::{Deserialize, Serialize};

use super::{
    Failure, ItemKey, Library, LibraryRef, ModuleEntry, PortableNeed, PortableTemplate,
    PortableType,
};
use crate::Program;
use crate::call::{PayloadIdentities, TypeIdentity};
use crate::capacity::CapacityReads;
use crate::crossing::{IntegerSites, StdCallee};
use crate::decisions::Decisions;
use crate::host::swift::isolation::BodyDigest;
use crate::layout::{IdentityEntry, Layouts};
use crate::reach::ReachUnit;
use crate::shared::{PoolReader, RecordPlace};
use crate::symbol::{CrateKey, SpanId, SpanLocations, Symbol, SymbolId};
use crate::{Origin, TableGroup, TargetFamily};

/// What the crates that call an item read of it beside the item, as written.
#[derive(Serialize, Default)]
pub(super) struct ExtrasRef<'ir> {
    pub(super) needs: &'ir [PortableNeed],
    pub(super) requirements: &'ir [PortableNeed],
    pub(super) codec_needs: &'ir [PortableType],
}

/// A library's file as written: `LibraryRef`'s non-skipped fields plus its module/extras indices.
#[derive(Serialize)]
pub(super) struct Header<'ir, 'library> {
    pub(super) library: &'library LibraryRef<'ir>,
    pub(super) modules: Vec<ModuleEntry>,
    pub(super) extras: Vec<(SymbolId, RecordPlace)>,
    pub(super) island_symbols: Vec<SymbolId>,
    pub(super) opaque: Vec<SymbolId>,
    /// How the crate's island is built, a record that only the crate's own generation reads.
    pub(super) island: Option<RecordPlace>,
}

/// Owned counterpart of `LibraryRef`'s serialized fields (exact same field order).
#[derive(Deserialize)]
struct LibraryCore {
    key: CrateKey,
    name: String,
    source_files: Vec<String>,
    payload_identities: Option<PayloadIdentities>,
    origin: Origin,
    decisions: Decisions,
    program: Program,
    integer_sites: Vec<(StdCallee, IntegerSites)>,
    target_family: TargetFamily,
    table_group: TableGroup,
    links: Vec<CrateKey>,
    spans: SpanLocations,
    symbols: Vec<Symbol>,
    keys: Vec<(ItemKey, SymbolId)>,
    failures: Vec<Failure>,
    island_only: Vec<SymbolId>,
    island_instances: Vec<(SymbolId, Vec<TypeIdentity>)>,
    island_threads: bool,
    makes_addresses: bool,
    layouts: Layouts,
    identity_templates: Vec<PortableTemplate>,
    composed_identities: Vec<IdentityEntry>,
    crossing_closures: Vec<SpanId>,
    plain_values: Vec<SpanId>,
    closure_instances: Vec<crate::host::web::workers::ClosureInstances>,
    value_instances: Vec<crate::host::web::workers::ValueInstances>,
    units: Vec<ReachUnit>,
    capacity: CapacityReads,
    digests: Vec<(SymbolId, BodyDigest)>,
    bound: Vec<SymbolId>,
}

/// Owned counterpart of `Header`, decoded directly from binary IR.
#[derive(Deserialize)]
pub(super) struct StoredHeader {
    library: LibraryCore,
    modules: Vec<ModuleEntry>,
    extras: Vec<(SymbolId, RecordPlace)>,
    island_symbols: Vec<SymbolId>,
    opaque: Vec<SymbolId>,
    island: Option<RecordPlace>,
}

impl StoredHeader {
    pub(super) fn into_library(self, pool: Rc<PoolReader>) -> Library {
        let core = self.library;
        Library {
            key: core.key,
            name: core.name,
            source_files: core.source_files,
            payload_identities: core.payload_identities,
            origin: core.origin,
            decisions: core.decisions,
            program: core.program,
            integer_sites: core.integer_sites,
            target_family: core.target_family,
            table_group: core.table_group,
            links: core.links,
            modules: self.modules,
            spans: core.spans,
            symbols: core.symbols,
            keys: core.keys,
            failures: core.failures,
            island_only: core.island_only,
            island_instances: core.island_instances,
            island_threads: core.island_threads,
            makes_addresses: core.makes_addresses,
            island: self.island,
            layouts: core.layouts,
            extras: self.extras,
            island_symbols: self.island_symbols,
            opaque: self.opaque,
            bound: core.bound,
            identity_templates: core.identity_templates,
            composed_identities: core.composed_identities,
            crossing_closures: core.crossing_closures,
            plain_values: core.plain_values,
            closure_instances: core.closure_instances,
            value_instances: core.value_instances,
            units: core.units,
            capacity: core.capacity,
            digests: core.digests,
            pool: Some(pool),
        }
    }
}
