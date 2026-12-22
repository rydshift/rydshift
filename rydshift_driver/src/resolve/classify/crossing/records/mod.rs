//! The structs and enums whose values cross field by field: the crate's, which a handle could
//! hold where they do not, and a linked crate's whose fields the crate can name.

use std::collections::BTreeSet;

use rustc_hir::def::{CtorKind, DefKind};
use rustc_hir::def_id::LOCAL_CRATE;
use rustc_middle::ty::{AdtDef, GenericArgsRef, GenericParamDefKind, Ty, TyCtxt, VariantDef};
use rydshift_ir::island::classification::homes::{Place, Relay};
use rydshift_ir::island::classification::records::{
    Celled, Fields, Record, RecordCodec, RecordCrossing, RecordKey, RecordParameter, RecordShape,
    Ways, Writer,
};
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::symbol::SymbolId;

use super::super::linked_place::linked_root;
use super::lending::Behind;
use super::lived::run_lived;
use super::normalized::field_type;
use super::{Crosser, Refused, Walked};
use named::sealed;

mod borrowing;
pub(in crate::resolve::classify) mod named;
mod relayed;
mod through;

/// How the codec of a struct or an enum names it from where it is written, what it is generic
/// over and requires of that, and where it is written.
pub(super) struct Named {
    pub(super) name: String,
    parameters: Vec<RecordParameter>,
    bounds: Vec<String>,
    through: Vec<String>,
    pub(super) place: Place,
    pub(super) relay: Relay,
}

/// The crates of the standard library, whose types cross only as the codec knows them.
const STANDARD_CRATES: [&str; 3] = ["core", "alloc", "std"];

impl<'tcx> Crosser<'_, 'tcx> {
    /// The fields of a variant as a pattern names them, each checked to cross `ways`: a field
    /// only given back may be anything a function gives back as bytes.
    fn fields(
        &mut self,
        variant: &VariantDef,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
        ways: Ways,
    ) -> Result<Fields, Refused> {
        let tcx = self.tcx();
        for field in &variant.fields {
            let field = field_type(tcx, field, arguments);
            match ways {
                Ways::Given => self.encoded(field, walked)?,
                Ways::Lent => self.lent(field, walked)?,
                Ways::Both if self.holds_borrow(field) && !self.celled => {
                    self.lent(field, walked)?;
                    self.encoded(field, walked)?;
                }
                Ways::Both => self.value(field, walked, ways)?,
            }
        }
        Ok(field_names(tcx, variant))
    }

    /// The struct or enum of the crate `adt` is, when a handle could hold its values: one
    /// declared in a module.
    pub(super) fn holdable(&self, adt: AdtDef<'tcx>) -> Option<SymbolId> {
        let tcx = self.tcx();
        let local = adt.did().as_local()?;
        (tcx.def_kind(tcx.local_parent(local)) == DefKind::Mod)
            .then(|| self.resolver.symbol_of(adt.did()))
            .flatten()
    }

    /// A struct or an enum, as a value that crosses field by field `ways`. Where one of the
    /// crate's does not, its values could cross by their handles were they kept in the island.
    pub(super) fn record(
        &mut self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
        ways: Ways,
    ) -> Result<(), Refused> {
        let seed = self.holdable(adt);
        let keepable = self.keepable;
        if seed.is_some_and(|seed| !self.handles.contains_key(&seed)) {
            self.keepable = keepable.saturating_add(1);
        }
        let crossed = self.where_it_is(self.field_behind(seed), |crosser| {
            crosser.record_fields(ty, adt, arguments, walked, ways)
        });
        self.keepable = keepable;
        crossed.map_err(|refused| self.unheld(ty, adt).unwrap_or(refused).seeding(seed))
    }

    /// Where the fields of a struct or an enum are, one `held` says a handle could hold: what
    /// holds a value the island keeps is kept whole where it can be, and is otherwise moved
    /// field by field where it is moved.
    pub(super) fn field_behind(&self, held: Option<SymbolId>) -> Behind {
        match (self.behind, held) {
            (Behind::Moved, Some(_)) => Behind::Owned,
            (behind, _) => behind,
        }
    }

    /// Why `adt`, whose values have a need, cannot stay in the island held by handles, which
    /// says why they cross field by field instead: the refusal of one whose fields do not.
    fn unheld(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Option<Refused> {
        let symbol = self.resolver.symbol_of(adt.did())?;
        let Some(Err(why)) = self.handles.get(&symbol) else {
            return None;
        };
        Some(Refused::of(ty, Some(why.clone())))
    }

    fn record_fields(
        &mut self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
        ways: Ways,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        if adt.is_union() {
            return Err(Refused::of(ty, None));
        }
        let local = adt.did().as_local();
        let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
            return Err(Refused::of(ty, None));
        };
        if let Some(crossed) = self.relayed(adt, symbol, |crosser| {
            crosser.record_fields(ty, adt, arguments, walked, ways)
        }) {
            return crossed;
        }
        let declaring = self.declaring(ty, adt)?;
        let key = RecordKey {
            symbol,
            writer: self.writer.clone(),
        };
        self.note(&key, walked);
        // A type holds itself only behind a box or in a collection, so each value of it is
        // finite and its codec reaches its own type only as a value is written or read. Whether
        // it crosses is decided where its walk began. A linked type generic over types is
        // checked at each of its instantiations. One known to cross some ways is walked again
        // for the ways it crosses with these. One known to borrow, lent or given back field by
        // field, is walked as if unknown, which refuses what it borrows: one changed in place
        // keeps its borrows where they are only in the island. One lent field by field that a
        // cell holds is read and written whole there too.
        let instantiated = arguments.types().next().is_some();
        let (known, covered) = match self.records.get(&key).map(Record::crossing) {
            Some(RecordCrossing::Bytes { ways: known }) => (Some(known), known.and(ways) == known),
            Some(RecordCrossing::Borrowing {
                cells: Celled::Held,
                ..
            }) if self.celled => return Ok(()),
            Some(RecordCrossing::Borrowing {
                cells: Celled::Never,
                ..
            }) if self.celled => return self.borrowing_celled(adt, arguments, walked, &key),
            Some(RecordCrossing::Borrowing { .. }) | None => (None, false),
        };
        // One found to cross moved, with a value the island keeps in it, may not cross here.
        let settled =
            covered && !instantiated && (self.behind == Behind::Moved || !self.holds_kept(ty));
        if settled || self.walked_for(&key, ways) {
            return Ok(());
        }
        let ways = known.map_or(ways, |known| known.and(ways));
        // A linked type only its own crate can build crosses through that crate's codec, which
        // the crate that writes it here reaches by its path.
        if local.is_none() && declaring != self.writer && sealed(tcx, adt) {
            return self.bridged(ty, adt, arguments, walked, ways, key);
        }
        let named = match (local, &declaring) {
            (Some(_), _) => self.local_named(ty, adt)?,
            (None, Writer::Linked { .. }) if declaring == self.writer => {
                self.hosted_named(ty, adt)?
            }
            (None, Writer::Own | Writer::Linked { .. }) => self.linked_record(ty, adt)?,
        };
        self.walking.push((key.clone(), ways));
        self.using.push(BTreeSet::new());
        let shape = if adt.is_enum() {
            adt.variants()
                .iter()
                .map(|variant| {
                    Ok((
                        variant.name.to_string(),
                        self.fields(variant, arguments, walked, ways)?,
                    ))
                })
                .collect::<Result<Vec<(String, Fields)>, Refused>>()
                .map(RecordShape::Enum)
        } else {
            self.fields(adt.non_enum_variant(), arguments, walked, ways)
                .map(RecordShape::Struct)
        };
        let uses = self.using.pop().unwrap_or_default();
        self.walking.pop();
        self.keep(
            key,
            Record {
                name: named.name,
                parameters: named.parameters,
                bounds: named.bounds,
                through: named.through,
                relays: BTreeSet::new(),
                run_lived: run_lived_fields(tcx, adt, arguments),
                lasting: false,
                place: named.place,
                relay: named.relay,
                codec: RecordCodec::Fields {
                    shape: shape?,
                    crossing: RecordCrossing::Bytes { ways },
                },
                uses,
            },
        );
        Ok(())
    }

    /// Keeps `record` as the codec of `key`, with every record an earlier walk of it found it
    /// uses: a type generic over types is walked at each instantiation, which reaches the
    /// records of that instantiation's arguments.
    pub(super) fn keep(&mut self, key: RecordKey, mut record: Record) {
        record.relays = self.relays.get(&key).cloned().unwrap_or_default();
        if let Some(earlier) = self.records.get(&key) {
            record.uses.extend(earlier.uses.iter().cloned());
            // A walk for more ways that began inside this one's ended first: what it found to
            // cross those ways stays.
            if let RecordCodec::Fields { crossing, .. } = &mut record.codec
                && let Some(both) = earlier.crossing().and(*crossing)
            {
                *crossing = both;
            }
        }
        self.records.insert(key, record);
    }

    /// Checks that `adt`, a record that borrows, which crosses field by field, crosses whole in the
    /// cell that holds it, as each of its fields does there, and has its codec read it so. It is
    /// marked first, which ends a walk that reaches it again.
    fn borrowing_celled(
        &mut self,
        adt: AdtDef<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
        key: &RecordKey,
    ) -> Result<(), Refused> {
        if let Some(Record {
            codec:
                RecordCodec::Fields {
                    crossing: RecordCrossing::Borrowing { cells, .. },
                    ..
                },
            ..
        }) = self.records.get_mut(key)
        {
            *cells = Celled::Held;
        }
        self.using.push(BTreeSet::new());
        let walk = adt.variants().iter().try_for_each(|variant| {
            self.fields(variant, arguments, walked, Ways::Both)
                .map(drop)
        });
        let uses = self.using.pop().unwrap_or_default();
        if let Some(record) = self.records.get_mut(key) {
            record.uses.extend(uses);
        }
        walk
    }

    /// Whether the fields of `record` are being walked for `ways` already, which a walk of them
    /// for those ways inside that one would repeat without end. A walk for ways that one does
    /// not cover goes on, as a payload an error holds is walked both ways inside a walk that
    /// gives the error back.
    fn walked_for(&self, record: &RecordKey, ways: Ways) -> bool {
        self.walking
            .iter()
            .any(|(walked, walking)| walked == record && walking.and(ways) == *walking)
    }

    /// Notes that `key` is a record what is being walked is made of.
    pub(super) fn note(&mut self, key: &RecordKey, walked: &mut Walked) {
        walked.records.insert(key.clone());
        if let Some(using) = self.using.last_mut() {
            using.insert(key.clone());
        }
    }

    /// The crate that declares `adt`, as a crate a codec is written into.
    pub(super) fn declaring(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Writer, Refused> {
        let tcx = self.tcx();
        let krate = adt.did().krate;
        if krate == LOCAL_CRATE {
            return Ok(Writer::Own);
        }
        let root = linked_root(tcx, krate)
            .map_err(|reason| Refused::of(ty, Some(Why::Unplaced(Box::new(reason)))))?;
        Ok(Writer::Linked {
            crate_name: tcx.crate_name(krate).to_string(),
            root,
        })
    }

    /// A struct or an enum that borrows, crossing `way`: one generic over lifetimes alone, whose
    /// fields are each lent, or each given back as what it borrows, and one generic over types
    /// too, given back. One generic over types and no lifetime borrows only where a type it is
    /// generic over does, so it crosses as any record does, by one codec at every instantiation.
    /// A value of it lent borrows what the program holds, so a handle never holds one: what
    /// keeps one from being lent is what a field holds.
    pub(super) fn borrowing_record(
        &mut self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
        way: Ways,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        if adt.is_union() {
            return Err(Refused::of(ty, None));
        }
        // A value the island keeps is held by a handle, never written field by field.
        if self.handle(ty, walked) {
            return Err(Refused::of(ty, Some(Why::Held)));
        }
        let parameters = &tcx.generics_of(adt.did()).own_params;
        let lifetimes = parameters
            .iter()
            .filter(|parameter| matches!(parameter.kind, GenericParamDefKind::Lifetime))
            .count();
        let generic = lifetimes != parameters.len();
        if generic && lifetimes == 0 {
            return self.record(ty, adt, arguments, walked, way);
        }
        let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
            return Err(Refused::of(ty, None));
        };
        if let Some(crossed) = self.relayed(adt, symbol, |crosser| {
            crosser.borrowing_record(ty, adt, arguments, walked, way)
        }) {
            return crossed;
        }
        let declaring = self.declaring(ty, adt)?;
        let key = RecordKey {
            symbol,
            writer: self.writer.clone(),
        };
        self.note(&key, walked);
        if self.walked_for(&key, way) {
            return Ok(());
        }
        // One a cell holds was walked whole there, as a cell reads it, and is walked field by
        // field now beside that.
        let (known, cells) = match self.records.get(&key).map(Record::crossing) {
            Some(RecordCrossing::Borrowing { ways, cells, .. }) => (Some(ways), cells),
            Some(RecordCrossing::Bytes { .. }) => (None, Celled::Held),
            None => (None, Celled::Never),
        };
        if known.is_some_and(|ways| ways.and(way) == ways) {
            return Ok(());
        }
        let named = match (adt.did().as_local(), &declaring) {
            (Some(_), _) => self.local_named(ty, adt)?,
            (None, Writer::Linked { .. }) if declaring == self.writer => {
                self.hosted_named(ty, adt)?
            }
            (None, Writer::Own | Writer::Linked { .. }) if generic => {
                self.linked_record(ty, adt)?
            }
            (None, Writer::Own | Writer::Linked { .. }) => self.linked_named(ty, adt)?,
        };
        // The codec of one generic over lifetimes alone names them as its writer elides them.
        let named = if generic {
            named
        } else {
            Named {
                parameters: Vec::new(),
                bounds: Vec::new(),
                through: Vec::new(),
                ..named
            }
        };
        self.walking.push((key.clone(), way));
        self.using.push(BTreeSet::new());
        let mut run_held = BTreeSet::new();
        let mut lasting = false;
        let mut crossing_fields = |(position, variant): (usize, &VariantDef)| {
            for (index, field) in variant.fields.iter().enumerate() {
                let field = field_type(tcx, field, arguments);
                if run_lived(field) {
                    run_held.insert((position, index));
                } else {
                    lasting |= self.lasts(field, walked);
                }
                if way != Ways::Given {
                    self.lent(field, walked)?;
                }
                if way != Ways::Lent {
                    self.encoded(field, walked)?;
                }
            }
            Ok::<Fields, Refused>(field_names(tcx, variant))
        };
        let shape = if adt.is_enum() {
            adt.variants()
                .iter()
                .enumerate()
                .map(|(position, variant)| {
                    Ok((
                        variant.name.to_string(),
                        crossing_fields((position, variant))?,
                    ))
                })
                .collect::<Result<Vec<(String, Fields)>, Refused>>()
                .map(RecordShape::Enum)
        } else {
            crossing_fields((0, adt.non_enum_variant())).map(RecordShape::Struct)
        };
        if lasting {
            self.lasting_records.push(adt.did());
        }
        let uses = self.using.pop().unwrap_or_default();
        self.walking.pop();
        self.keep(
            key,
            Record {
                name: named.name,
                parameters: named.parameters,
                bounds: named.bounds,
                through: named.through,
                relays: BTreeSet::new(),
                run_lived: run_held,
                lasting,
                place: named.place,
                relay: named.relay,
                codec: RecordCodec::Fields {
                    shape: shape?,
                    crossing: RecordCrossing::Borrowing {
                        lifetimes,
                        ways: known.map_or(way, |ways| ways.and(way)),
                        cells,
                    },
                },
                uses,
            },
        );
        Ok(())
    }
}

/// The fields of `variant` as a pattern names them.
fn field_names(tcx: TyCtxt<'_>, variant: &VariantDef) -> Fields {
    match variant.ctor_kind() {
        Some(CtorKind::Const) => Fields::Unit,
        Some(CtorKind::Fn) => Fields::Tuple(variant.fields.len()),
        None => Fields::Named(
            variant
                .fields
                .iter()
                .map(|field| field.ident(tcx).to_string())
                .collect(),
        ),
    }
}

/// The fields of `adt` at `arguments` that borrow text the island keeps for the rest of the run,
/// each by the place of its variant and its own, which are read whole rather than lent.
fn run_lived_fields<'tcx>(
    tcx: TyCtxt<'tcx>,
    adt: AdtDef<'tcx>,
    arguments: GenericArgsRef<'tcx>,
) -> BTreeSet<(usize, usize)> {
    adt.variants()
        .iter()
        .enumerate()
        .flat_map(|(position, variant)| {
            variant
                .fields
                .iter()
                .enumerate()
                .filter(move |(_, field)| run_lived(field_type(tcx, field, arguments)))
                .map(move |(index, _)| (position, index))
        })
        .collect()
}
