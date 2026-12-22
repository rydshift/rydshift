//! A type of the crate's whose fields name projections of its parameters, as `Fuse<I>` names
//! `<I as Iterator>::Item`: the IR names it at each of them, after its type arguments, as the
//! code that names it normalizes it, since a back end may hold the type generic at them.

use rydshift_ir::types::Tys;
use std::rc::Rc;

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, AdtDef, EarlyBinder, GenericArgsRef, Ty, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::Resolver;

/// What conforms to protocols of the platform's that a type's fields name: each the trait that
/// stands for the protocol and the type, of the type's own parameters, that implements it.
pub(in crate::resolve) type Contents<'tcx> = Rc<[(DefId, Ty<'tcx>)]>;

impl<'tcx> Resolver<'tcx> {
    /// What conforms, for a value of `ty`, to the protocol the trait `trait_def` stands for.
    pub(in crate::resolve) fn content(
        &self,
        trait_def: DefId,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<Type> {
        let trait_id = self.symbol_of(trait_def)?;
        if ty.has_param() && self.recorded_projections.borrow().is_some() {
            let mut recorded = self.recorded_contents.borrow_mut();
            if !recorded.contains(&(trait_def, ty)) {
                recorded.push((trait_def, ty));
            }
        }
        Some(Type::Projection {
            trait_ref: Box::new(TraitRef {
                trait_id: TraitId::User(trait_id),
                self_ty: self.resolve_type(ty, span),
                arguments: Vec::new(),
            }),
            associated: AssociatedTypeId::Std(StdAssociatedType::Content),
        })
    }

    /// What conforms to protocols of the platform's that the fields of `adt` name, in its own
    /// parameters: those `Adt::projections` lists after the projections Rust names.
    pub(in crate::resolve) fn adt_contents(&self, adt: AdtDef<'tcx>) -> Contents<'tcx> {
        self.adt_projections(adt);
        self.adt_contents
            .borrow()
            .get(&adt.did())
            .map_or_else(|| Rc::from([]), Rc::clone)
    }

    /// Records `ty`, a projection met while a type's fields are resolved to find theirs.
    pub(super) fn record_projection(&self, ty: Ty<'tcx>) {
        if let Some(recorded) = self.recorded_projections.borrow_mut().as_mut()
            && !recorded.contains(&ty)
        {
            recorded.push(ty);
        }
    }

    /// Records, while a type's fields are searched, the projections of its parameters an object
    /// of `principal`, a trait of the crate's, fixes by its trait's arguments: what its methods
    /// name of a bound of the trait's parameters, as `dyn Feed<Origin>` takes an `Origin::Item`.
    pub(super) fn record_object_projections(&self, principal: ty::ExistentialTraitRef<'tcx>) {
        if self.recorded_projections.borrow().is_none() {
            return;
        }
        let tcx = self.tcx;
        let arguments = principal
            .with_self_ty(tcx, tcx.types.trait_object_dummy_self)
            .args;
        for item in tcx.associated_items(principal.def_id).in_definition_order() {
            if !item.is_fn() {
                continue;
            }
            let signature = tcx
                .fn_sig(item.def_id)
                .instantiate_identity()
                .skip_normalization()
                .skip_binder();
            for ty in signature.inputs_and_output {
                ty.walk()
                    .filter_map(|part| part.as_type())
                    .for_each(|part| {
                        if let ty::Alias(_, alias) = part.kind()
                            && matches!(alias.kind, ty::AliasTyKind::Projection { .. })
                            && let ty::Param(parameter) = alias.self_ty().kind()
                            && parameter.index != 0
                        {
                            let fixed = EarlyBinder::bind(tcx, part)
                                .instantiate(tcx, arguments)
                                .skip_normalization();
                            if fixed.has_param() {
                                self.record_projection(tcx.erase_and_anonymize_regions(fixed));
                            }
                        }
                    });
            }
        }
    }

    /// The projections the fields of `adt` name, in its own parameters, in the order resolving
    /// them meets them: those `Adt::projections` lists.
    pub(in crate::resolve) fn adt_projections(&self, adt: AdtDef<'tcx>) -> Rc<[Ty<'tcx>]> {
        if let Some(known) = self.adt_projections.borrow().get(&adt.did()) {
            return Rc::clone(known);
        }
        // A type that holds itself is named there at its type arguments alone, which what the
        // rest of its fields name already covers.
        self.adt_projections
            .borrow_mut()
            .insert(adt.did(), Rc::from([]));
        let tcx = self.tcx;
        let identity = ty::GenericArgs::identity_for_item(tcx, adt.did());
        let _owner = self.enter(adt.did());
        let outer = self.recorded_projections.replace(Some(Vec::new()));
        let outer_contents = self.recorded_contents.take();
        // Resolving the type reports what its fields cannot be; here they are only searched.
        let loud = self.quiet.replace(true);
        for field in adt.all_fields() {
            self.resolve_type(
                field.ty(tcx, identity).skip_normalization(),
                tcx.def_span(field.did),
            );
        }
        self.quiet.set(loud);
        let projections: Rc<[Ty<'tcx>]> = self
            .recorded_projections
            .replace(outer)
            .unwrap_or_default()
            .into();
        let contents = self.recorded_contents.replace(outer_contents);
        self.adt_contents
            .borrow_mut()
            .insert(adt.did(), contents.into());
        self.adt_projections
            .borrow_mut()
            .insert(adt.did(), Rc::clone(&projections));
        projections
    }

    /// The IR type of the crate's type `adt` at `args`: its type arguments, then each projection
    /// its fields name at them, normalized where the type is named.
    pub(super) fn user_adt_type(
        &self,
        adt: AdtDef<'tcx>,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Type {
        let Some(symbol) = self.symbol_of(adt.did()) else {
            return self.unresolved_type(ty, span);
        };
        let tcx = self.tcx;
        let mut arguments: Vec<Type> = args
            .types()
            .map(|argument| self.resolve_type(argument, span))
            .collect();
        for projection in self.adt_projections(adt).iter() {
            let instantiated = tcx.erase_and_anonymize_regions(
                EarlyBinder::bind(tcx, *projection)
                    .instantiate(tcx, args)
                    .skip_normalization(),
            );
            match tcx.try_normalize_erasing_regions(
                self.typing_env(),
                ty::Unnormalized::new_wip(instantiated),
            ) {
                Ok(normalized) => arguments.push(self.resolve_type(normalized, span)),
                // Generic code whose bounds do not prove the projection's trait names it as it
                // is, as a witness of an impl of the type is generic at it.
                Err(_) if instantiated.has_param() => {
                    arguments.push(self.resolve_type(instantiated, span));
                }
                // No value can be obtained at an associated type whose trait has no impl.
                Err(_) => arguments.push(Type::Never),
            }
        }
        for (trait_def, conforming) in self.adt_contents(adt).iter() {
            let instantiated = self.normalized(
                EarlyBinder::bind(tcx, *conforming)
                    .instantiate(tcx, args)
                    .skip_normalization(),
            );
            match self.content(*trait_def, instantiated, span) {
                Some(content) => arguments.push(content),
                None => return self.unresolved_type(ty, span),
            }
        }
        Type::Adt(
            symbol,
            Tys::new(arguments),
            Box::new(self.const_arguments(args, span)),
        )
    }
}
