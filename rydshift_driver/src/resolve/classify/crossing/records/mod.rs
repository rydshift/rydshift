//! The structs and enums whose values cross field by field: the crate's, which a handle could
//! hold where they do not, and a linked crate's whose fields the crate can name.

use std::collections::BTreeSet;

use rustc_hir::def::{CtorKind, DefKind};
use rustc_hir::def_id::{DefId, LOCAL_CRATE};
use rustc_middle::ty::{
    AdtDef, GenericArgsRef, GenericParamDefKind, Ty, TyCtxt, TyKind, VariantDef,
};
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::records::{
    Fields, Record, RecordCodec, RecordCrossing, RecordKey, RecordParameter, RecordShape, Ways,
    Writer,
};
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::symbol::SymbolId;

use super::super::linked_place::linked_root;
use super::{Crosser, Refused, Walked, borrows, is_generic};
use named::sealed;

pub(in crate::resolve::classify) mod named;

/// How the codec of a struct or an enum names it from where it is written, what it is generic
/// over and requires of that, and where it is written.
struct Named {
    name: String,
    parameters: Vec<RecordParameter>,
    bounds: Vec<String>,
    place: Place,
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
            let field = field.ty(tcx, arguments).skip_normalization();
            match ways {
                Ways::Given => self.encoded(field, walked)?,
                Ways::Lent | Ways::Both => self.value(field, walked, ways)?,
            }
        }
        Ok(field_names(tcx, variant))
    }

    /// The struct or enum of the crate `adt` is, when a handle could hold its values: one that
    /// is generic over no type, declared in a module.
    pub(super) fn holdable(&self, adt: AdtDef<'tcx>) -> Option<SymbolId> {
        let tcx = self.tcx();
        let local = adt.did().as_local()?;
        (!is_generic(tcx, local) && tcx.def_kind(tcx.local_parent(local)) == DefKind::Mod)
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
            .map_err(|refused| refused.seeding(seed))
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
        let refused = |why| Refused::of(ty, Some(why));
        if adt.is_union() {
            return Err(Refused::of(ty, None));
        }
        let local = adt.did().as_local();
        if local.is_some_and(|local| is_generic(tcx, local)) {
            return Err(refused(Why::Generic));
        }
        let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
            return Err(Refused::of(ty, None));
        };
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
        // for the ways it crosses with these.
        let instantiated = arguments.types().next().is_some();
        let (known, covered) = match self.records.get(&key).map(Record::crossing) {
            Some(RecordCrossing::Bytes { ways: known }) => (Some(known), known.and(ways) == known),
            Some(RecordCrossing::Borrowing { .. }) => (None, true),
            None => (None, false),
        };
        if (covered && !instantiated) || self.walking.contains(&adt.did()) {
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
        self.walking.push(adt.did());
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
        self.records.insert(
            key,
            Record {
                name: named.name,
                parameters: named.parameters,
                bounds: named.bounds,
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

    /// Notes that `key` is a record what is being walked is made of.
    fn note(&mut self, key: &RecordKey, walked: &mut Walked) {
        walked.records.insert(key.clone());
        if let Some(using) = self.using.last_mut() {
            using.insert(key.clone());
        }
    }

    /// The crate that declares `adt`, as a crate a codec is written into.
    fn declaring(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Writer, Refused> {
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
    /// fields are each lent, or each given back as what it borrows. A value of it lent borrows
    /// what the program holds, so a handle never holds one: what keeps one from being lent is
    /// what a field holds.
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
        if self.handle(ty, walked).is_some() {
            return Err(Refused::of(ty, Some(Why::Held)));
        }
        let parameters = &tcx.generics_of(adt.did()).own_params;
        if parameters
            .iter()
            .any(|parameter| !matches!(parameter.kind, GenericParamDefKind::Lifetime))
        {
            return Err(Refused::of(ty, Some(Why::Generic)));
        }
        let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
            return Err(Refused::of(ty, None));
        };
        let declaring = self.declaring(ty, adt)?;
        let key = RecordKey {
            symbol,
            writer: self.writer.clone(),
        };
        self.note(&key, walked);
        if self.walking.contains(&adt.did()) {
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
            (None, Writer::Own | Writer::Linked { .. }) => self.linked_named(ty, adt)?,
        };
        self.walking.push(adt.did());
        self.using.push(BTreeSet::new());
        let mut crossing_fields = |variant: &VariantDef| -> Result<Fields, Refused> {
            for field in &variant.fields {
                let field = field.ty(tcx, arguments).skip_normalization();
                match way {
                    // The export holds what it lends for the call alone.
                    Ways::Lent | Ways::Both
                        if field
                            .walk()
                            .filter_map(|part| part.as_region())
                            .any(|region| region.is_static()) =>
                    {
                        return Err(Refused::of(field, Some(Why::Static)));
                    }
                    Ways::Lent | Ways::Both => self.lent(field, walked)?,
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
        self.records.insert(
            key,
            Record {
                name: named.name,
                parameters: named.parameters,
                bounds: named.bounds,
                place: named.place,
                codec: RecordCodec::Fields {
                    shape: shape?,
                    crossing: RecordCrossing::Borrowing {
                        lifetimes: parameters.len(),
                        ways: known.map_or(way, |ways| ways.and(way)),
                    },
                },
                uses,
            },
        );
        Ok(())
    }
}

/// Whether a value of `ty` may borrow: `ty` borrows, or a struct or an enum in it of no crate
/// of the standard library has a field that does, at any depth. `seen` is what is looked into.
pub(super) fn holds_borrow<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>, seen: &mut Vec<DefId>) -> bool {
    borrows(ty)
        || ty
            .walk()
            .filter_map(|part| part.as_type())
            .any(|part| match part.kind() {
                TyKind::Adt(adt, arguments)
                    if !STANDARD_CRATES.contains(&tcx.crate_name(adt.did().krate).as_str())
                        && !seen.contains(&adt.did()) =>
                {
                    seen.push(adt.did());
                    adt.all_fields().any(|field| {
                        holds_borrow(tcx, field.ty(tcx, arguments).skip_normalization(), seen)
                    })
                }
                _ => false,
            })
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
