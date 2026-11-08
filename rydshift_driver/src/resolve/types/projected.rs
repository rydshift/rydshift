//! A type of the crate's whose fields name projections of its parameters, as `Fuse<I>` names
//! `<I as Iterator>::Item`: the IR names it at each of them, after its type arguments, as the
//! code that names it normalizes it, since a back end may hold the type generic at them.

use std::rc::Rc;

use rustc_middle::ty::{self, AdtDef, EarlyBinder, GenericArgsRef, Ty, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::types::Type;

use super::super::Resolver;

impl<'tcx> Resolver<'tcx> {
    /// Records `ty`, a projection met while a type's fields are resolved to find theirs.
    pub(super) fn record_projection(&self, ty: Ty<'tcx>) {
        if let Some(recorded) = self.recorded_projections.borrow_mut().as_mut()
            && !recorded.contains(&ty)
        {
            recorded.push(ty);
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
                Err(_) => {
                    self.error(
                        span,
                        format!(
                            "rydshift: `{ty}` holds a value of `{instantiated}`, which is no type here"
                        ),
                    );
                    return Type::Never;
                }
            }
        }
        Type::Adt(
            symbol,
            arguments,
            Box::new(self.const_arguments(args, span)),
        )
    }
}
