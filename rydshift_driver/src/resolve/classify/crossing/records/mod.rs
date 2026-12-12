//! The structs and enums whose values cross field by field: the crate's, which a handle could
//! hold where they do not, and a linked crate's whose fields the crate can name.

use std::collections::BTreeSet;

use rustc_hir::def::{CtorKind, DefKind};
use rustc_hir::def_id::{DefId, LOCAL_CRATE};
use rustc_middle::ty::{
    AdtDef, GenericArgKind, GenericArgsRef, GenericParamDefKind, Ty, TyCtxt, TyKind,
    TypeVisitableExt, VariantDef,
};
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::records::{
    Fields, Record, RecordCodec, RecordCrossing, RecordKey, RecordParameter, RecordShape, Ways,
    Writer,
};
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::symbol::SymbolId;

use super::super::linked_place::linked_root;
use super::lived::run_lived;
use super::normalized::field_type;
use super::owned::owned_in;
use super::{Crosser, Refused, Walked, borrows, holds_values, is_marker};
use named::sealed;

pub(in crate::resolve::classify) mod named;
mod through;

/// How the codec of a struct or an enum names it from where it is written, what it is generic
/// over and requires of that, and where it is written.
pub(super) struct Named {
    pub(super) name: String,
    parameters: Vec<RecordParameter>,
    bounds: Vec<String>,
    through: Vec<String>,
    pub(super) place: Place,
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
                Ways::Lent | Ways::Both => self.value(field, walked, ways)?,
            }
        }
        Ok(field_names(tcx, variant))
    }

    /// The struct or enum of the crate `adt` is, when a handle could hold its values: one whose
    /// values are alike whatever it is generic over (`holds_values`), declared in a module.
    pub(super) fn holdable(&self, adt: AdtDef<'tcx>) -> Option<SymbolId> {
        let tcx = self.tcx();
        let local = adt.did().as_local()?;
        (holds_values(tcx, local) && tcx.def_kind(tcx.local_parent(local)) == DefKind::Mod)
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
        self.record_fields(ty, adt, arguments, walked, ways)
            .map_err(|refused| self.unheld(ty, adt).unwrap_or(refused).seeding(seed))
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
        // keeps its borrows where they are only in the island.
        let instantiated = arguments.types().next().is_some();
        let (known, covered) = match self.records.get(&key).map(Record::crossing) {
            Some(RecordCrossing::Bytes { ways: known }) => (Some(known), known.and(ways) == known),
            Some(RecordCrossing::Borrowing { .. }) | None => (None, false),
        };
        if (covered && !instantiated) || self.walked_for(&key, ways) {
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
                place: named.place,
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

    /// Whether the fields of `record` are being walked for `ways` already, which a walk of them
    /// for those ways inside that one would repeat without end. A walk for ways that one does
    /// not cover goes on, as a payload an error holds is walked both ways inside a walk that
    /// gives the error back.
    fn walked_for(&self, record: &RecordKey, ways: Ways) -> bool {
        self.walking
            .iter()
            .any(|(walked, walking)| walked == record && walking.and(ways) == *walking)
    }

    /// What `walk` finds of `adt`, a type of the crate a linked crate's type holds where that
    /// crate's codec is being walked: it crosses by the crate's own codec, through which that
    /// crate's is implemented for it here. Nothing where the crate's own codec is being walked.
    pub(super) fn relayed(
        &mut self,
        adt: AdtDef<'tcx>,
        symbol: SymbolId,
        walk: impl FnOnce(&mut Self) -> Result<(), Refused>,
    ) -> Option<Result<(), Refused>> {
        let Writer::Linked { crate_name, .. } = &self.writer else {
            return None;
        };
        if !adt.did().is_local() {
            return None;
        }
        let host = crate_name.clone();
        let key = RecordKey {
            symbol,
            writer: Writer::Own,
        };
        self.relays
            .entry(key.clone())
            .or_default()
            .insert(host.clone());
        let writer = std::mem::replace(&mut self.writer, Writer::Own);
        let crossed = walk(self);
        self.writer = writer;
        if let Some(record) = self.records.get_mut(&key) {
            record.relays.insert(host);
        }
        Some(crossed)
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
        // What an export holds for a lent one names it at `'static`, which says how each field
        // is read, and nothing of a type it is generic over says that, unless no field reads a
        // value of one; its lifetimes are named there in place of those its bounds name.
        let generic = lifetimes != parameters.len();
        if generic && way != Ways::Given && !lent_generically(tcx, adt.did(), lifetimes) {
            return Err(Refused::of(ty, Some(Why::Generic)));
        }
        if generic && lifetimes == 0 && way == Ways::Given {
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
        let known = match self.records.get(&key).map(Record::crossing) {
            Some(RecordCrossing::Borrowing { ways, .. }) => Some(ways),
            Some(RecordCrossing::Bytes { .. }) => return Err(Refused::of(ty, None)),
            None => None,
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
        let mut crossing_fields = |variant: &VariantDef| -> Result<Fields, Refused> {
            for field in &variant.fields {
                let field = field_type(tcx, field, arguments);
                match way {
                    // The export holds what it lends for the call alone; a marker holds nothing.
                    Ways::Lent | Ways::Both
                        if !is_marker(field)
                            && field
                                .walk()
                                .filter_map(|part| part.as_region())
                                .any(|region| region.is_static()) =>
                    {
                        return Err(Refused::of(field, Some(Why::Static)));
                    }
                    Ways::Lent => self.lent(field, walked)?,
                    // What is changed in place is written back field by field, which an owned
                    // value beside a borrow is not.
                    Ways::Both => {
                        self.lent(field, walked)?;
                        if let Some(owned) = owned_in(tcx, field, &mut Vec::new()) {
                            return Err(Refused::of(owned, Some(Why::OwnedInBorrow)));
                        }
                    }
                    Ways::Given => self.encoded(field, walked)?,
                }
            }
            Ok(field_names(tcx, variant))
        };
        let shape = if adt.is_enum() {
            adt.variants()
                .iter()
                .map(|variant| Ok((variant.name.to_string(), crossing_fields(variant)?)))
                .collect::<Result<Vec<(String, Fields)>, Refused>>()
                .map(RecordShape::Enum)
        } else {
            crossing_fields(adt.non_enum_variant()).map(RecordShape::Struct)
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
                place: named.place,
                codec: RecordCodec::Fields {
                    shape: shape?,
                    crossing: RecordCrossing::Borrowing {
                        lifetimes,
                        ways: known.map_or(way, |ways| ways.and(way)),
                    },
                },
                uses,
            },
        );
        Ok(())
    }
}

/// Whether the struct or enum `did`, generic over types, is lent by a codec generic over them: no
/// field reads a value of one, and, where it has `lifetimes`, its bounds name none.
fn lent_generically(tcx: TyCtxt<'_>, did: DefId, lifetimes: usize) -> bool {
    named::read_parameters(tcx, did).is_empty()
        && (lifetimes == 0
            || !tcx
                .param_env(did)
                .caller_bounds()
                .any(|clause| clause.has_free_regions()))
}

impl<'tcx> Crosser<'_, 'tcx> {
    /// Whether a value of `ty` may borrow other than what lives for the rest of the run, which
    /// crosses as bytes (`holds_borrow`). A value the island keeps, of a type that names no
    /// lifetime, borrows only what lives for the run, and crosses by its handle, so it holds none.
    pub(super) fn holds_borrow(&self, ty: Ty<'tcx>) -> bool {
        let kept = |part: Ty<'tcx>| match part.kind() {
            TyKind::Adt(adt, arguments) => {
                !arguments
                    .iter()
                    .any(|argument| argument.as_region().is_some())
                    && self
                        .resolver
                        .symbol_of(adt.did())
                        .is_some_and(|symbol| matches!(self.handles.get(&symbol), Some(Ok(_))))
            }
            _ => false,
        };
        holds_borrow(self.tcx(), ty, &mut Vec::new(), &kept)
    }
}

/// Whether a value of `ty` may borrow other than what lives for the rest of the run, which
/// crosses as bytes. A struct or an enum of no crate of the standard library borrows where a
/// field does, at any depth, whatever lifetimes it names; one of the standard library wherever
/// it names one; a marker never, nor what `kept` says crosses by a handle. `seen` is the structs
/// and enums looked into, each at its arguments: one met again holds a borrow only where the walk
/// that first met it found one, and that walk has answered already.
fn holds_borrow<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    seen: &mut Vec<Ty<'tcx>>,
    kept: &dyn Fn(Ty<'tcx>) -> bool,
) -> bool {
    match ty.kind() {
        _ if is_marker(ty) || run_lived(ty) || kept(ty) => false,
        TyKind::Ref(..) => true,
        TyKind::Adt(adt, arguments)
            if !STANDARD_CRATES.contains(&tcx.crate_name(adt.did().krate).as_str()) =>
        {
            if seen.contains(&ty) {
                return false;
            }
            seen.push(ty);
            adt.all_fields()
                .any(|field| holds_borrow(tcx, field_type(tcx, field, arguments), seen, kept))
        }
        TyKind::Adt(_, arguments) => arguments.iter().any(|argument| match argument.kind() {
            GenericArgKind::Lifetime(_) => true,
            GenericArgKind::Type(argument) => holds_borrow(tcx, argument, seen, kept),
            GenericArgKind::Const(_) => false,
        }),
        TyKind::Tuple(fields) => fields
            .iter()
            .any(|field| holds_borrow(tcx, field, seen, kept)),
        TyKind::Array(element, _) | TyKind::Slice(element) => {
            holds_borrow(tcx, *element, seen, kept)
        }
        _ => borrows(ty),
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
