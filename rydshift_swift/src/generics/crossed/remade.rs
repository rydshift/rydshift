//! A method of a trait object crossing a call whose own bounds the body holds no proof of, where
//! each is `Clone` or `Copy` of a closure the caller holds as the runtime's `Owning`: an object
//! generic code makes of a parameter it takes as a function. Rust calls the method only where the
//! bound holds at the type the caller of that code instantiates it at, and an `Owning` meets both
//! itself, made again from clones or copies of what it holds where its closure's clone copies,
//! and itself where it holds nothing a clone copies. So the method's entry is the impl's, handed
//! the runtime's witness of the `Owning`.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::{CROSSING, Instantiation, Toward};
use crate::body::Lowering;
use crate::generics::handed::iterated::converted::ImplForm;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// `ty` written of each member of an object, `members`, where it names one as a parameter of the
/// member's name.
pub(super) fn named_members(ty: &Type, members: &[(String, Type)]) -> Type {
    ty.with_parameters(&|parameter| {
        members
            .iter()
            .find(|(name, _)| *name == parameter.name)
            .map(|(_, member)| member.clone())
    })
}

/// `bound` written of `members`.
pub(super) fn named_bound(bound: &TraitRef, members: &[(String, Type)]) -> TraitRef {
    TraitRef {
        trait_id: bound.trait_id,
        self_ty: named_members(&bound.self_ty, members),
        arguments: bound
            .arguments
            .iter()
            .map(|argument| argument.map_type(|ty| named_members(ty, members)))
            .collect(),
    }
}

/// The runtime's witness of `bound`, a `Clone` or a `Copy`, at `held`, where that is an `Owning`.
fn owning_witness(bound: &TraitRef, held: &SwiftType) -> Option<SwiftType> {
    let remade = match bound.trait_id {
        TraitId::Std(StdTrait::Clone) => Runtime::OwningClone,
        TraitId::Std(StdTrait::Copy) => Runtime::OwningCopy,
        TraitId::Std(_) | TraitId::User(_) => return None,
    };
    let SwiftType::Named { arguments, .. } = held else {
        return None;
    };
    (Runtime::Owning.ty(arguments.clone()) == *held).then(|| remade.ty(arguments.clone()))
}

impl Lowering<'_, '_> {
    /// Whether `method`, of an object whose members are `members` of the callee's terms, has
    /// bounds of its own that bear a proof, each a `Clone` or a `Copy` of what the caller holds
    /// as an `Owning`.
    pub(super) fn remade_method(
        &mut self,
        method: SymbolId,
        members: &[(String, Type)],
        instantiation: &Instantiation,
        span: SpanId,
    ) -> Option<bool> {
        let Some(declared) = self.module.context.index.trait_method(method) else {
            return Some(false);
        };
        let mut bearing = false;
        for bound in &declared.generics.bounds {
            if !self.module.proof_bearing(bound) {
                continue;
            }
            bearing = true;
            let fixed = named_bound(bound, members);
            let caller = self.ty(&instantiation.instantiated(&fixed.self_ty), span)?;
            if owning_witness(&fixed, &caller).is_none() {
                return Some(false);
            }
        }
        Some(bearing)
    }

    /// The witness of `bound`, a bound of such a method written of the object's members, at the
    /// form the original's slot is of: the callee's, converted from the caller's where the two
    /// hold the `Owning` otherwise.
    pub(super) fn remade_witness(
        &mut self,
        fixed: &TraitRef,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftType> {
        let form = self
            .module
            .callee_type(&fixed.self_ty, instantiation, span)?;
        match toward {
            Toward::Callee => match owning_witness(fixed, &form) {
                Some(witness) => Some(witness),
                None => self.module.unsupported(Some(span), CROSSING),
            },
            Toward::Caller => {
                let caller = self.ty(&instantiation.instantiated(&fixed.self_ty), span)?;
                let Some(witness) = owning_witness(fixed, &caller) else {
                    return self.module.unsupported(Some(span), CROSSING);
                };
                if form == caller {
                    return Some(witness);
                }
                self.module.form_witness(
                    &ImplForm {
                        form,
                        item: None,
                        caller,
                    },
                    (fixed, &witness),
                    None,
                    &[],
                    span,
                )
            }
        }
    }
}
