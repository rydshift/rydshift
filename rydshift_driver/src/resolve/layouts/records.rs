//! The records of local impls of traits, which hand the functions their members call the
//! layouts those need, in the impl's generics.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{EarlyBinder, GenericArgsRef, TypeVisitableExt};
use rydshift_ir::layout::{ArgumentLayout, Layouts};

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

    /// What a member's function needs that the record holds, in the impl's generics.
    pub(super) fn member_needs(
        &self,
        record: &Record<'tcx>,
        member: &Member<'tcx>,
        needs: &Needs<'tcx>,
    ) -> Vec<LayoutNeed<'tcx>> {
        let Ok(needed) = self.needs_of(member.function, needs) else {
            return Vec::new();
        };
        needed
            .into_iter()
            .filter_map(|need| self.held(record, member, need))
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
                .map(|need| match self.held(record, member, need) {
                    Some(held) => self
                        .handed(record.implementation, held, needs, span)
                        .unwrap_or(ArgumentLayout::Unknown),
                    None => self
                        .required_position(member.function, need, requirements)
                        .map_or(ArgumentLayout::Unknown, ArgumentLayout::Requirement),
                })
                .collect();
            layouts
                .members
                .insert((implementation, function), layouts.sites.len());
            layouts.sites.push(handed);
        }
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
    /// a method of a trait's impl whose needs are built from its impl's parameters and its own
    /// both, or from its own where its trait's crate requires them of no call, and a destructor,
    /// which drop glue calls.
    pub(super) fn reject_unhanded(
        &self,
        records: &[Record<'tcx>],
        needs: &Needs<'tcx>,
        requirements: &Needs<'tcx>,
    ) {
        let tcx = self.tcx;
        let destructor = tcx.lang_items().drop_trait();
        for record in records {
            let dropping = tcx.impl_opt_trait_id(record.implementation) == destructor;
            for member in &record.members {
                if !member.function.is_local() {
                    continue;
                }
                let needed = needs.get(&member.function).map_or(&[][..], Vec::as_slice);
                let parent = tcx.generics_of(member.function).parent_count;
                if dropping && needed.iter().any(|need| need.kind.hard()) {
                    self.error_in(
                        member.function,
                        tcx.def_span(member.function),
                        "rydshift: a destructor that sorts values of types built from its type's parameters is not generated: drop glue hands it no layouts",
                    );
                } else if let Some(own) = needed.iter().find(|need| {
                    need.kind.hard()
                        && !below(need.ty, parent)
                        && self
                            .required_position(member.function, **need, requirements)
                            .is_none()
                }) {
                    self.error_in(
                        member.function,
                        tcx.def_span(member.function),
                        format!(
                            "rydshift: this method is handed whole the layout of `{}`, built from its impl's type parameters and its own both, which neither its impl's record nor a call through its trait knows",
                            own.ty
                        ),
                    );
                }
            }
        }
    }
}
