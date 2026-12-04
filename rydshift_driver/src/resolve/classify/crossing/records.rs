//! The structs and enums whose values cross field by field: the crate's, which a handle could
//! hold where they do not, and a linked crate's whose fields the crate can name.

use std::collections::BTreeSet;

use rustc_hir::def::{CtorKind, DefKind};
use rustc_hir::def_id::{CRATE_DEF_ID, DefId, LOCAL_CRATE};
use rustc_middle::ty::print::{PrintTraitRefExt, with_crate_prefix, with_no_trimmed_paths};
use rustc_middle::ty::{
    AdtDef, Clause, ClauseKind, GenericArgsRef, GenericParamDefKind, Ty, TyCtxt, TyKind, VariantDef,
};
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::records::{
    Fields, Record, RecordCodec, RecordCrossing, RecordKey, RecordParameter, RecordShape, Ways,
    Writer,
};
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::island::manifest::Position;
use rydshift_ir::symbol::SymbolId;

use super::super::home::place;
use super::super::linked_place::{linked_place, linked_root};
use super::{Crosser, Refused, Walked, borrows, is_generic};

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
        if adt.destructor(tcx).is_some() {
            return Err(refused(Why::Destructor));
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

    /// `adt`, a linked type only its own crate can build, crossing `ways` as `key` writes it:
    /// its codec written into that crate, and one here that writes and reads it through that one.
    fn bridged(
        &mut self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
        ways: Ways,
        key: RecordKey,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        let declaring = self.declaring(ty, adt)?;
        let Writer::Linked { crate_name, .. } = &declaring else {
            return Err(Refused::of(ty, None));
        };
        // A type another crate cannot name, or one generic over what the crate that writes it
        // gives it, is not written through another crate's codec.
        if !tcx.visibility(adt.did()).is_public()
            || tcx
                .generics_of(adt.did())
                .own_params
                .iter()
                .any(|parameter| !matches!(parameter.kind, GenericParamDefKind::Lifetime))
        {
            return Err(Refused::of(ty, Some(Why::Sealed)));
        }
        let host = crate_name.clone();
        let place = self.root_place(ty)?;
        let writer = std::mem::replace(&mut self.writer, declaring);
        self.using.push(BTreeSet::new());
        let hosted = self.record_fields(ty, adt, arguments, walked, ways);
        let uses = self.using.pop().unwrap_or_default();
        self.writer = writer;
        hosted?;
        let name = with_no_trimmed_paths!(with_crate_prefix!(tcx.def_path_str(adt.did())));
        self.records.insert(
            key,
            Record {
                name: format!("::{name}"),
                parameters: Vec::new(),
                bounds: Vec::new(),
                place,
                codec: RecordCodec::Bridged { host, ways },
                uses,
            },
        );
        Ok(())
    }

    /// The root of the crate whose codec writes the values being walked, where the codecs of
    /// linked types are written.
    fn root_place(&self, ty: Ty<'tcx>) -> Result<Place, Refused> {
        match &self.writer {
            Writer::Own => place(self.tcx(), CRATE_DEF_ID, self.shared)
                .map_err(|reason| Refused::of(ty, Some(Why::Unplaced(Box::new(reason))))),
            Writer::Linked { root, .. } => Ok(Place {
                file: root.clone(),
                position: Position::End,
            }),
        }
    }

    /// How the codec of `adt`, a linked crate's type written into that crate, names it from the
    /// module that declares it, which is where it is written.
    fn hosted_named(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Named, Refused> {
        let tcx = self.tcx();
        let refused = |why| Refused::of(ty, Some(why));
        if tcx
            .generics_of(adt.did())
            .own_params
            .iter()
            .any(|parameter| !matches!(parameter.kind, GenericParamDefKind::Lifetime))
        {
            return Err(refused(Why::Generic));
        }
        let place = linked_place(tcx, adt.did())
            .map_err(|reason| refused(Why::Unplaced(Box::new(reason))))?;
        Ok(Named {
            name: format!("super::{}", tcx.item_name(adt.did())),
            parameters: Vec::new(),
            bounds: Vec::new(),
            place,
        })
    }

    /// How the codec of `adt`, a type of the crate, names it from the module that declares it,
    /// which is where it is written.
    fn local_named(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Named, Refused> {
        let tcx = self.tcx();
        let refused = |why| Refused::of(ty, Some(why));
        let Some(local) = adt.did().as_local() else {
            return Err(Refused::of(ty, None));
        };
        let module = tcx.local_parent(local);
        if tcx.def_kind(module) != DefKind::Mod {
            return Err(refused(Why::Local));
        }
        let place = place(tcx, module, self.shared)
            .map_err(|reason| refused(Why::Unplaced(Box::new(reason))))?;
        Ok(Named {
            name: format!("super::{}", tcx.item_ident(local)),
            parameters: Vec::new(),
            bounds: Vec::new(),
            place,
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

    /// How the codec of `adt`, a linked crate's type, names it from the crate's root, where it
    /// is written. The crate lends or writes a value of it only where it names every field.
    fn linked_named(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Named, Refused> {
        let tcx = self.tcx();
        let did = adt.did();
        if STANDARD_CRATES.contains(&tcx.crate_name(did.krate).as_str()) {
            return Err(Refused::of(ty, None));
        }
        if sealed(tcx, adt) {
            return Err(Refused::of(ty, Some(Why::Sealed)));
        }
        let name = with_no_trimmed_paths!(with_crate_prefix!(tcx.def_path_str(did)));
        let place = self.root_place(ty)?;
        Ok(Named {
            name: format!("::{name}"),
            parameters: Vec::new(),
            bounds: Vec::new(),
            place,
        })
    }

    /// How the codec of `adt`, a linked crate's type, names it from the crate's root, what it
    /// is generic over and where it is written: the root, whose codec's traits are the crate's
    /// own. The crate builds a value of it only where it names every field.
    fn linked_record(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Named, Refused> {
        let tcx = self.tcx();
        let did = adt.did();
        let Named { name, place, .. } = self.linked_named(ty, adt)?;
        let bounds = tcx.param_env(did).caller_bounds();
        let sized = tcx.lang_items().sized_trait();
        // Whether the declaration requires the type parameter numbered `index` to be sized,
        // which it does unless it relaxes that.
        let sized_bound = |index: u32| {
            bounds.clone().any(|clause| {
                clause.as_trait_clause().is_some_and(|bound| {
                    Some(bound.def_id()) == sized
                        && matches!(
                            bound.self_ty().skip_binder().kind(),
                            TyKind::Param(param) if param.index == index
                        )
                })
            })
        };
        let mut parameters = Vec::new();
        for parameter in &tcx.generics_of(did).own_params {
            let name = parameter.name.to_string();
            parameters.push(match parameter.kind {
                GenericParamDefKind::Type { .. } => RecordParameter::Type {
                    name,
                    sized: sized_bound(parameter.index),
                },
                GenericParamDefKind::Const { .. } => RecordParameter::Const {
                    name,
                    ty: with_no_trimmed_paths!(with_crate_prefix!(
                        tcx.type_of(parameter.def_id)
                            .instantiate_identity()
                            .skip_normalization()
                            .to_string()
                    )),
                },
                GenericParamDefKind::Lifetime => return Err(Refused::of(ty, None)),
            });
        }
        let required = bounds
            .filter_map(|clause| required(tcx, clause, sized))
            .collect();
        Ok(Named {
            name,
            parameters,
            bounds: required,
            place,
        })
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

/// What `clause` of a linked type's declaration requires, as a predicate of a `where` clause:
/// a trait a parameter implements, with an associated type it fixes, or what it outlives. That
/// it is sized goes with the parameter, and what only follows from the others is left to them.
fn required<'tcx>(tcx: TyCtxt<'tcx>, clause: Clause<'tcx>, sized: Option<DefId>) -> Option<String> {
    with_no_trimmed_paths!(with_crate_prefix!(match clause.kind().skip_binder() {
        ClauseKind::Trait(bound) if Some(bound.def_id()) != sized => Some(format!(
            "{}: {}",
            bound.self_ty(),
            bound.trait_ref.print_only_trait_path()
        )),
        ClauseKind::Projection(fixed) => {
            let trait_ref = fixed.projection_term.trait_ref(tcx);
            let mut arguments: Vec<String> = trait_ref
                .args
                .iter()
                .skip(1)
                .map(|argument| argument.to_string())
                .collect();
            arguments.push(format!(
                "{} = {}",
                tcx.item_name(fixed.def_id()),
                fixed.term
            ));
            Some(format!(
                "{}: {}<{}>",
                trait_ref.self_ty(),
                tcx.def_path_str(trait_ref.def_id),
                arguments.join(", ")
            ))
        }
        ClauseKind::TypeOutlives(outlives) => Some(format!("{}: {}", outlives.0, outlives.1)),
        ClauseKind::Trait(_)
        | ClauseKind::RegionOutlives(_)
        | ClauseKind::ConstArgHasType(..)
        | ClauseKind::WellFormed(_)
        | ClauseKind::ConstEvaluatable(_)
        | ClauseKind::HostEffect(_)
        | ClauseKind::UnstableFeature(_) => None,
    }))
}

/// Whether another crate cannot build a value of `adt`: it is not public, or holds a field that
/// is not, or something of it is `#[non_exhaustive]`.
pub(in crate::resolve::classify) fn sealed(tcx: TyCtxt<'_>, adt: AdtDef<'_>) -> bool {
    !tcx.visibility(adt.did()).is_public()
        || adt.is_variant_list_non_exhaustive()
        || adt.variants().iter().any(|variant| {
            variant.is_field_list_non_exhaustive()
                || variant.fields.iter().any(|field| !field.vis.is_public())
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
