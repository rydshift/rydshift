//! How the codec of a struct or an enum names it from where it is written: the crate's own type
//! from its module, a linked crate's from the crate's root, generic over what the type is and
//! requiring what its declaration requires, and one only its own crate can build through that
//! crate's codec, written into it.

use std::collections::BTreeSet;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId};
use rustc_middle::ty::print::{PrintTraitRefExt, with_crate_prefix, with_no_trimmed_paths};
use rustc_middle::ty::{
    AdtDef, Clause, ClauseKind, GenericArgsRef, GenericParamDefKind, Ty, TyCtxt, TyKind,
};
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::records::{
    Record, RecordCodec, RecordKey, RecordParameter, Ways, Writer,
};
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::island::manifest::Position;

use super::super::super::home::place;
use super::super::super::linked_place::linked_place;
use super::super::{Crosser, Refused, Walked};
use super::{Named, STANDARD_CRATES};

impl<'tcx> Crosser<'_, 'tcx> {
    /// `adt`, a linked type only its own crate can build, crossing `ways` as `key` writes it:
    /// its codec written into that crate, and one here that writes and reads it through that one.
    pub(super) fn bridged(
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
    pub(super) fn root_place(&self, ty: Ty<'tcx>) -> Result<Place, Refused> {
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
    pub(super) fn hosted_named(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Named, Refused> {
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
    pub(super) fn local_named(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Named, Refused> {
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

    /// How the codec of `adt`, a linked crate's type, names it from the crate's root, where it
    /// is written. The crate lends or writes a value of it only where it names every field.
    pub(super) fn linked_named(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Named, Refused> {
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
    pub(super) fn linked_record(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Named, Refused> {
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

/// What `clause` of a linked type's declaration requires, as a predicate of a `where` clause:
/// a trait a parameter implements, with an associated type it fixes, or what it outlives. That
/// it is sized goes with the parameter, and what only follows from the others is left to them.
pub(super) fn required<'tcx>(
    tcx: TyCtxt<'tcx>,
    clause: Clause<'tcx>,
    sized: Option<DefId>,
) -> Option<String> {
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
