//! How the codec of a struct or an enum names it from where it is written: the crate's own type
//! from its module, a linked crate's from the crate's root, generic over what the type is and
//! requiring what its declaration requires, and one only its own crate can build through that
//! crate's codec, written into it.

use std::collections::{BTreeMap, BTreeSet};

use rustc_attr_ir::LangItem;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId};
use rustc_middle::ty::print::{
    PrintTraitRefExt, with_crate_prefix, with_no_trimmed_paths, with_no_visible_paths,
};
use rustc_middle::ty::{
    AdtDef, Clause, ClauseKind, GenericArgs, GenericArgsRef, GenericParamDefKind, Ty, TyCtxt,
    TyKind,
};
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::records::{
    Keyed, Record, RecordCodec, RecordKey, RecordParameter, Ways, Writer,
};
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::island::manifest::Position;
use rydshift_ir::island::shim::rooted::rooted;
use rydshift_ir::std_item::StdType;

use super::super::super::home::place;
use super::super::super::linked_place::linked_place;
use super::super::{Crosser, Refused, Walked};
use super::through::Required;
use super::{Named, STANDARD_CRATES};
use crate::resolve::paths::std_path;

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
        // A type another crate cannot name is not written through another crate's codec. One
        // generic over types has a codec there generic over them, which this one instantiates.
        if !tcx.visibility(adt.did()).is_public() {
            return Err(Refused::of(ty, Some(Why::Sealed)));
        }
        let generic = tcx
            .generics_of(adt.did())
            .own_params
            .iter()
            .any(|parameter| !matches!(parameter.kind, GenericParamDefKind::Lifetime));
        let (mut parameters, bounds) = if generic {
            generic_parts(tcx, adt.did(), &BTreeSet::new())
        } else {
            (Vec::new(), Vec::new())
        };
        // What its own crate's codec requires is required of the type as a whole.
        for parameter in &mut parameters {
            if let RecordParameter::Type { keyed, .. } = parameter {
                *keyed = Keyed::default();
            }
        }
        let host = crate_name.clone();
        let place = self.root_place(ty)?;
        let writer = std::mem::replace(&mut self.writer, declaring);
        self.using.push(BTreeSet::new());
        let hosted = self.record_fields(ty, adt, arguments, walked, ways);
        let uses = self.using.pop().unwrap_or_default();
        self.writer = writer;
        hosted?;
        let name = self.writer_path(adt.did());
        let through = if generic {
            let identity = GenericArgs::identity_for_item(tcx, adt.did());
            vec![self.writer_type(Ty::new_adt(tcx, adt, identity))]
        } else {
            Vec::new()
        };
        self.keep(
            key,
            Record {
                name,
                parameters,
                bounds,
                through,
                relays: BTreeSet::new(),
                place,
                codec: RecordCodec::Bridged { host, ways },
                uses,
            },
        );
        Ok(())
    }

    /// The path of `did`, a linked crate's item, as the crate whose codec writes the values being
    /// walked names it: as the crate being analysed sees it, a path through the writer itself
    /// starting at `crate` there, and one through the crate being analysed, which another
    /// writer cannot name, as the item's own crate declares it.
    pub(super) fn writer_path(&self, did: DefId) -> String {
        let within = self.writer_text(&|| self.tcx().def_path_str(did));
        if within.starts_with("crate::") {
            within
        } else {
            rooted(&within)
        }
    }

    /// What `print` writes, as the crate whose codec writes the values being walked names it.
    pub(super) fn writer_text(&self, print: &dyn Fn() -> String) -> String {
        let visible = with_no_trimmed_paths!(with_crate_prefix!(print()));
        match &self.writer {
            Writer::Own => visible,
            Writer::Linked { crate_name, .. } if visible.contains("crate::") => from_within(
                &with_no_visible_paths!(with_no_trimmed_paths!(with_crate_prefix!(print()))),
                crate_name,
            ),
            Writer::Linked { crate_name, .. } => from_within(&visible, crate_name),
        }
    }

    /// The root of the crate whose codec writes the values being walked, where the codecs of
    /// linked types are written.
    pub(in crate::resolve::classify::crossing) fn root_place(
        &self,
        ty: Ty<'tcx>,
    ) -> Result<Place, Refused> {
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
    /// module that declares it, which is where it is written, generic over what it is generic
    /// over.
    pub(in crate::resolve::classify::crossing) fn hosted_named(
        &self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
    ) -> Result<Named, Refused> {
        let tcx = self.tcx();
        let place = linked_place(tcx, adt.did())
            .map_err(|reason| Refused::of(ty, Some(Why::Unplaced(Box::new(reason)))))?;
        let Required { read, through } = self.required_of(adt);
        let (parameters, bounds) = generic_parts(tcx, adt.did(), &read);
        let krate = tcx.crate_name(adt.did().krate);
        let bounds = bounds
            .iter()
            .map(|bound| from_within(bound, krate.as_str()))
            .collect();
        Ok(Named {
            name: format!("super::{}", tcx.item_name(adt.did())),
            parameters,
            bounds,
            through,
            place,
        })
    }

    /// How the codec of `adt`, a type of the crate, names it from the module that declares it,
    /// which is where it is written.
    pub(in crate::resolve::classify::crossing) fn local_named(
        &self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
    ) -> Result<Named, Refused> {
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
        let Required { read, through } = self.required_of(adt);
        let (parameters, bounds) = generic_parts(tcx, adt.did(), &read);
        Ok(Named {
            name: format!("super::{}", tcx.item_ident(local)),
            parameters,
            bounds,
            through,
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
        let name = self.writer_path(did);
        let place = self.root_place(ty)?;
        Ok(Named {
            name,
            parameters: Vec::new(),
            bounds: Vec::new(),
            through: Vec::new(),
            place,
        })
    }

    /// How the codec of `adt`, a linked crate's type, names it from the crate's root, what it
    /// is generic over and where it is written: the root, whose codec's traits are the crate's
    /// own. The crate builds a value of it only where it names every field.
    pub(super) fn linked_record(&self, ty: Ty<'tcx>, adt: AdtDef<'tcx>) -> Result<Named, Refused> {
        let tcx = self.tcx();
        let Named { name, place, .. } = self.linked_named(ty, adt)?;
        let Required { read, through } = self.required_of(adt);
        let (parameters, bounds) = generic_parts(tcx, adt.did(), &read);
        let bounds = match &self.writer {
            Writer::Own => bounds,
            Writer::Linked { crate_name, .. } => bounds
                .iter()
                .map(|bound| from_within(bound, crate_name))
                .collect(),
        };
        Ok(Named {
            name,
            parameters,
            bounds,
            through,
            place,
        })
    }
}

/// What the codec of `did`, a struct or an enum, is generic over, in order, and what its
/// declaration requires of that, each a predicate of a `where` clause, its lifetimes among what
/// it is generic over as they are declared. The codec reads a value of those `read` numbers.
pub(in crate::resolve::classify::crossing) fn generic_parts(
    tcx: TyCtxt<'_>,
    did: DefId,
    read: &BTreeSet<u32>,
) -> (Vec<RecordParameter>, Vec<String>) {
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
    let keyed = keyed_parameters(tcx, did);
    let mut parameters = Vec::new();
    for parameter in &tcx.generics_of(did).own_params {
        let name = parameter.name.to_string();
        parameters.push(match parameter.kind {
            GenericParamDefKind::Type { .. } => RecordParameter::Type {
                name,
                sized: sized_bound(parameter.index),
                keyed: keyed.get(&parameter.index).copied().unwrap_or_default(),
                read: read.contains(&parameter.index),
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
            GenericParamDefKind::Lifetime => RecordParameter::Lifetime { name },
        });
    }
    let required = bounds
        .filter_map(|clause| required(tcx, clause, sized))
        .collect();
    (parameters, required)
}

/// The type parameters of `did`, by their indices, that a field holds other than through a marker.
pub(in crate::resolve::classify) fn read_parameters(tcx: TyCtxt<'_>, did: DefId) -> BTreeSet<u32> {
    let identity = GenericArgs::identity_for_item(tcx, did);
    let mut read = BTreeSet::new();
    for field in tcx.adt_def(did).all_fields() {
        let mut parts = field.ty(tcx, identity).skip_normalization().walk();
        while let Some(part) = parts.next() {
            match part.as_type().map(|part| part.kind()) {
                Some(TyKind::Adt(adt, _)) if adt.is_phantom_data() => parts.skip_current_subtree(),
                Some(TyKind::Param(parameter)) => {
                    read.insert(parameter.index);
                }
                _ => {}
            }
        }
    }
    read
}

/// How many types of fields `keyed_parameters` looks into: a type whose fields hold it at ever
/// larger arguments has no end to them.
const KEYED_WALK: usize = 4096;

/// The type parameters of `did`, by their indices, that are in the key of an ordered or a hashed
/// collection a field holds, directly or through the fields of a struct or an enum it holds, at
/// each of the arguments it holds it at, with the kinds of collection. Past `KEYED_WALK` types,
/// every type parameter is taken to be in the keys of both.
fn keyed_parameters(tcx: TyCtxt<'_>, did: DefId) -> BTreeMap<u32, Keyed> {
    let mut keyed: BTreeMap<u32, Keyed> = BTreeMap::new();
    let identity = GenericArgs::identity_for_item(tcx, did);
    let mut seen = vec![Ty::new_adt(tcx, tcx.adt_def(did), identity)];
    let mut pending: Vec<Ty<'_>> = tcx
        .adt_def(did)
        .all_fields()
        .map(|field| field.ty(tcx, identity).skip_normalization())
        .collect();
    while let Some(field) = pending.pop() {
        for part in field.walk().filter_map(|part| part.as_type()) {
            let TyKind::Adt(adt, arguments) = part.kind() else {
                continue;
            };
            match StdType::parse(&std_path(tcx, adt.did())) {
                Some(
                    collection @ (StdType::BTreeMap
                    | StdType::BTreeSet
                    | StdType::HashMap
                    | StdType::HashSet),
                ) => {
                    let hashed = matches!(collection, StdType::HashMap | StdType::HashSet);
                    let key = arguments.types().next();
                    for inner in key.iter().flat_map(|key| key.walk()) {
                        if let Some(TyKind::Param(parameter)) =
                            inner.as_type().map(|inner| inner.kind())
                        {
                            let kinds = keyed.entry(parameter.index).or_default();
                            if hashed {
                                kinds.hashed = true;
                            } else {
                                kinds.ordered = true;
                            }
                        }
                    }
                }
                Some(_) => {}
                None if seen.len() >= KEYED_WALK => {
                    let every = Keyed {
                        ordered: true,
                        hashed: true,
                    };
                    return tcx
                        .generics_of(did)
                        .own_params
                        .iter()
                        .filter(|parameter| {
                            matches!(parameter.kind, GenericParamDefKind::Type { .. })
                        })
                        .map(|parameter| (parameter.index, every))
                        .collect();
                }
                None if !seen.contains(&part) => {
                    seen.push(part);
                    pending.extend(
                        adt.all_fields()
                            .map(|inner| inner.ty(tcx, arguments).skip_normalization()),
                    );
                }
                None => {}
            }
        }
    }
    keyed
}

/// What `clause` of a linked type's declaration requires, as a predicate of a `where` clause:
/// a trait a parameter implements, with an associated type it fixes, or what it outlives. That
/// it is sized, or of a size known at run time, goes with the parameter, and what only follows
/// from the others is left to them.
pub(super) fn required<'tcx>(
    tcx: TyCtxt<'tcx>,
    clause: Clause<'tcx>,
    sized: Option<DefId>,
) -> Option<String> {
    with_no_trimmed_paths!(with_crate_prefix!(match clause.kind().skip_binder() {
        ClauseKind::Trait(bound)
            if Some(bound.def_id()) == sized
                || tcx.is_lang_item(bound.def_id(), LangItem::MetaSized)
                || tcx.is_lang_item(bound.def_id(), LangItem::PointeeSized) =>
        {
            None
        }
        ClauseKind::Trait(bound) => Some(format!(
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
        ClauseKind::RegionOutlives(_)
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

/// `path`, printed from another crate, as the crate `krate` names it from within: each path that
/// starts at that crate starts at `crate`.
fn from_within(path: &str, krate: &str) -> String {
    let prefix = format!("{krate}::");
    let mut within = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(at) = rest.find(&prefix) {
        let (before, from) = rest.split_at(at);
        within.push_str(before);
        // A path starts there where no identifier or path separator runs into it.
        let starts = !before
            .chars()
            .next_back()
            .is_some_and(|last| last.is_alphanumeric() || last == '_' || last == ':');
        within.push_str(if starts { "crate::" } else { prefix.as_str() });
        rest = from.get(prefix.len()..).unwrap_or_default();
    }
    within.push_str(rest);
    within
}

#[cfg(test)]
mod tests {
    use super::from_within;

    #[test]
    fn a_path_from_the_declaring_crate_starts_at_crate_within_it() {
        assert_eq!(
            from_within("T: syn::parse::Parse + core::fmt::Debug", "syn"),
            "T: crate::parse::Parse + core::fmt::Debug"
        );
        assert_eq!(
            from_within("<T as syn::spanned::Spanned>::Out: oursyn::Kept", "syn"),
            "<T as crate::spanned::Spanned>::Out: oursyn::Kept"
        );
        assert_eq!(
            from_within("T: other::syn::Mark", "syn"),
            "T: other::syn::Mark"
        );
        assert_eq!(
            from_within("toml::value::Datetime", "toml"),
            "crate::value::Datetime"
        );
    }
}
