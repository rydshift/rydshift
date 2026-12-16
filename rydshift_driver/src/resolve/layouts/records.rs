//! The records of local impls of traits, which hand the functions their members call the
//! layouts those need, in the impl's generics.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    ConstKind, EarlyBinder, GenericArgKind, GenericArgsRef, Ty, TyKind, TypeVisitableExt,
};
use rydshift_ir::layout::{ArgumentLayout, Layouts};
use rydshift_ir::link::NeedKind;

use super::{LayoutNeed, Needs, below};
use crate::resolve::Resolver;

/// A function the record of an impl calls.
pub(super) struct Member<'tcx> {
    pub(super) function: DefId,
    /// The arguments the record calls it at, in the generics of its parent: none for a method
    /// of the impl, whose parent the impl is, and the trait's at the impl for one it provides.
    pub(super) parent_arguments: Option<GenericArgsRef<'tcx>>,
}

pub(super) struct Record<'tcx> {
    pub(super) implementation: DefId,
    pub(super) members: Vec<Member<'tcx>>,
}

impl<'tcx> Resolver<'tcx> {
    /// The local impls of traits whose records hand their members layouts.
    pub(super) fn records(&self) -> Vec<Record<'tcx>> {
        let tcx = self.tcx;
        let mut records = Vec::new();
        for (_, implementations) in tcx.all_local_trait_impls(()) {
            for implementation in implementations {
                let implementation = implementation.to_def_id();
                if self.symbol_of(implementation).is_none() || self.is_set_aside(implementation) {
                    continue;
                }
                let Some(trait_ref) = tcx.impl_opt_trait_ref(implementation) else {
                    continue;
                };
                let trait_ref = trait_ref.instantiate_identity().skip_normalization();
                let implemented = tcx.impl_item_implementor_ids(implementation);
                let mut members: Vec<Member<'tcx>> = tcx
                    .associated_items(implementation)
                    .in_definition_order()
                    .filter(|item| tcx.def_kind(item.def_id) == DefKind::AssocFn)
                    .map(|item| Member {
                        function: item.def_id,
                        parent_arguments: None,
                    })
                    .collect();
                members.extend(
                    tcx.provided_trait_methods(trait_ref.def_id)
                        .filter(|provided| !implemented.contains_key(&provided.def_id))
                        .map(|provided| Member {
                            function: provided.def_id,
                            parent_arguments: Some(trait_ref.args),
                        }),
                );
                records.push(Record {
                    implementation,
                    members,
                });
            }
        }
        records
    }

    /// A need of a member's function in the impl's generics, or none for one built from the
    /// function's own type parameters, which a call through the trait cannot hand.
    fn held(
        &self,
        record: &Record<'tcx>,
        member: &Member<'tcx>,
        need: LayoutNeed<'tcx>,
    ) -> Option<LayoutNeed<'tcx>> {
        let parent = self.tcx.generics_of(member.function).parent_count;
        if !below(need.ty, parent) {
            return None;
        }
        let ty = match member.parent_arguments {
            Some(arguments) => self.settled_type(
                record.implementation,
                EarlyBinder::bind(self.tcx, need.ty)
                    .instantiate(self.tcx, arguments)
                    .skip_normalization(),
            ),
            None => need.ty,
        };
        Some(LayoutNeed {
            ty,
            kind: need.kind,
        })
    }

    /// The type parameters a need of `function`, a method of an impl, is built from, where
    /// neither the impl's record nor a call through its trait knows it whole: built from the
    /// impl's parameters and its own both, or from its own where a linked trait's crate requires
    /// it of no call. Generic code is handed its layout from the program's table, keyed by their
    /// identities, which the record and the call each hand: every call of a method of a trait
    /// other crates implement hands its own type parameters' (`exported_requirements`).
    pub(super) fn tabled_parameters(
        &self,
        function: DefId,
        need: LayoutNeed<'tcx>,
        requirements: &Needs<'tcx>,
    ) -> Option<Vec<Ty<'tcx>>> {
        let parent = self.tcx.generics_of(function).parent_count;
        if below(need.ty, parent) || self.tcx.impl_of_assoc(function).is_none() {
            return None;
        }
        if let Some((method, required)) = self.requirement_of(function, need) {
            let unrequired = !method.is_local()
                && self
                    .requirements_of(method, requirements)
                    .is_ok_and(|known| known.iter().all(|known| known.ty != required.ty));
            if !unrequired {
                return None;
            }
        }
        // A const parameter keys it as `[(); N]`, a type whose identity is a function of `N`.
        let mut parameters = Vec::new();
        for part in need.ty.walk() {
            let parameter = match part.kind() {
                GenericArgKind::Type(ty) if matches!(ty.kind(), TyKind::Param(_)) => ty,
                GenericArgKind::Const(constant)
                    if matches!(constant.kind(), ConstKind::Param(_)) =>
                {
                    Ty::new_array_with_const_len(self.tcx, self.tcx.types.unit, constant)
                }
                GenericArgKind::Type(_)
                | GenericArgKind::Const(_)
                | GenericArgKind::Lifetime(_) => {
                    continue;
                }
            };
            if !parameters.contains(&parameter) {
                parameters.push(parameter);
            }
        }
        Some(parameters)
    }

    /// What a member's function needs that the record holds, in the impl's generics: of what
    /// is handed from the table, the identities of the impl's parameters it is keyed by.
    pub(super) fn member_needs(
        &self,
        record: &Record<'tcx>,
        member: &Member<'tcx>,
        (needs, requirements): (&Needs<'tcx>, &Needs<'tcx>),
    ) -> Vec<LayoutNeed<'tcx>> {
        let Ok(needed) = self.needs_of(member.function, needs) else {
            return Vec::new();
        };
        let parent = self.tcx.generics_of(member.function).parent_count;
        needed
            .into_iter()
            .flat_map(
                |need| match self.tabled_parameters(member.function, need, requirements) {
                    Some(parameters) => parameters
                        .into_iter()
                        .filter(|parameter| below(*parameter, parent))
                        .map(|ty| LayoutNeed {
                            ty,
                            kind: NeedKind::Whole,
                        })
                        .collect(),
                    None => self
                        .held(record, member, need)
                        .into_iter()
                        .collect::<Vec<_>>(),
                },
            )
            .filter(|need| need.ty.has_param())
            .collect()
    }

    /// The site of what each member of a record hands its function: a layout the record holds
    /// or knows, one the call of the trait's method hands for what its own type parameters
    /// build, and none for a need nothing can hand.
    pub(super) fn member_sites(
        &self,
        record: &Record<'tcx>,
        needs: &Needs<'tcx>,
        requirements: &Needs<'tcx>,
        layouts: &mut Layouts,
    ) {
        let Some(implementation) = self.symbol_of(record.implementation) else {
            return;
        };
        let span = self.tcx.def_span(record.implementation);
        for member in &record.members {
            let Ok(needed) = self.needs_of(member.function, needs) else {
                continue;
            };
            if needed.is_empty() {
                continue;
            }
            let Some(function) = self.symbol_of(member.function) else {
                continue;
            };
            let handed = needed
                .into_iter()
                .map(|need| {
                    if let Some(parameters) =
                        self.tabled_parameters(member.function, need, requirements)
                    {
                        return self.tabled_member_layout(
                            record,
                            member.function,
                            need.ty,
                            parameters,
                            (needs, requirements),
                        );
                    }
                    match self.held(record, member, need) {
                        Some(held) => self
                            .handed(record.implementation, held, needs, span)
                            .unwrap_or(ArgumentLayout::Unknown),
                        None => self
                            .required_position(member.function, need, requirements)
                            .map(ArgumentLayout::Requirement)
                            // Only a hash map's growth reads what may be missing.
                            .or_else(|| {
                                (need.kind != NeedKind::Soft)
                                    .then(|| self.framed_position(member.function, need.ty))
                                    .flatten()
                            })
                            .unwrap_or(ArgumentLayout::Unknown),
                    }
                })
                .collect();
            layouts
                .members
                .insert((implementation, function), layouts.sites.len());
            layouts.sites.push(handed);
        }
    }

    /// What the record hands `function` for `ty`, which it is handed from the table, keyed by
    /// `parameters`: the impl's, which the record holds, and the method's own, which the call
    /// of the trait's method hands.
    fn tabled_member_layout(
        &self,
        record: &Record<'tcx>,
        function: DefId,
        ty: Ty<'tcx>,
        parameters: Vec<Ty<'tcx>>,
        (needs, requirements): (&Needs<'tcx>, &Needs<'tcx>),
    ) -> ArgumentLayout {
        let parent = self.tcx.generics_of(function).parent_count;
        let span = self.tcx.def_span(function);
        let layouts = parameters
            .iter()
            .map(|parameter| {
                let need = LayoutNeed {
                    ty: *parameter,
                    kind: NeedKind::Whole,
                };
                if below(*parameter, parent) {
                    self.handed(record.implementation, need, needs, span)
                } else {
                    self.required_position(function, need, requirements)
                        .map(ArgumentLayout::Requirement)
                        .or_else(|| self.framed_position(function, *parameter))
                }
            })
            .collect::<Option<Vec<_>>>();
        match layouts {
            Some(layouts) => ArgumentLayout::Tabled(Box::new(
                self.tabled_layout(function, ty, parameters, layouts),
            )),
            None => {
                // Another crate's calls of its trait's method hand what the method's own type
                // parameters are from the frame of the call it runs under (`framed_position`).
                let message = format!(
                    "rydshift: what keys the layout of `{ty}` in the program's table is not handed"
                );
                self.error_in(function, span, message);
                ArgumentLayout::Unknown
            }
        }
    }

    /// Where `parameter`, an own type parameter of `function`, a method of the crate's impl of
    /// another crate's trait, is among those the call it is reached under hands it while it runs
    /// (`calls/framings.rs`): that crate's own calls of the method hand none.
    fn framed_position(&self, function: DefId, parameter: Ty<'tcx>) -> Option<ArgumentLayout> {
        let tcx = self.tcx;
        let foreign = tcx
            .associated_item(function)
            .trait_item_def_id()
            .is_some_and(|method| !method.is_local());
        let rustc_middle::ty::TyKind::Param(param) = parameter.kind() else {
            return None;
        };
        if !foreign {
            return None;
        }
        let member = self.symbol_of(function)?;
        self.caches.framed_members.borrow_mut().insert(member);
        tcx.generics_of(function)
            .own_params
            .iter()
            .filter(|own| matches!(own.kind, rustc_middle::ty::GenericParamDefKind::Type { .. }))
            .position(|own| own.index == param.index)
            .map(|position| ArgumentLayout::Framed { member, position })
    }

    /// The position of `need`, one of `function`'s built from its own type parameters, among
    /// what each call of the trait's method it meets hands it.
    fn required_position(
        &self,
        function: DefId,
        need: LayoutNeed<'tcx>,
        requirements: &Needs<'tcx>,
    ) -> Option<usize> {
        let (method, required) = self.requirement_of(function, need)?;
        self.requirements_of(method, requirements)
            .ok()?
            .iter()
            .position(|known| known.ty == required.ty)
    }

    /// Reports the functions that need what nothing hands them, where it decides what they do:
    /// a method of a trait's impl whose need is built from its own parameters where its trait's
    /// crate requires them of no call, or from its impl's and its own and a const parameter.
    pub(super) fn reject_unhanded(
        &self,
        records: &[Record<'tcx>],
        needs: &Needs<'tcx>,
        requirements: &Needs<'tcx>,
    ) {
        let tcx = self.tcx;
        for record in records {
            for member in &record.members {
                if !member.function.is_local() {
                    continue;
                }
                let needed = needs.get(&member.function).map_or(&[][..], Vec::as_slice);
                let parent = tcx.generics_of(member.function).parent_count;
                if let Some(own) = needed.iter().find(|need| {
                    need.kind.hard()
                        && !below(need.ty, parent)
                        && self
                            .required_position(member.function, **need, requirements)
                            .is_none()
                        && self
                            .tabled_parameters(member.function, **need, requirements)
                            .is_none()
                }) {
                    self.error_in(
                        member.function,
                        tcx.def_span(member.function),
                        format!(
                            "rydshift: this method is handed the layout of `{}`, which neither its impl's record nor a call through its trait hands",
                            own.ty
                        ),
                    );
                }
            }
        }
    }
}
