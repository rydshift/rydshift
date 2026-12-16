//! What a call's instantiation knows of how the callee holds each of its types.

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::handed::Callee;
use super::super::programs::ProgramCallable;
use super::{Instantiation, StandIn, tracks};
use crate::SwiftCodegen;
use crate::items::projected::matched;
use crate::types::substituted::substituted;

impl Instantiation {
    /// Holds a parameter as `stand_in` does, in place of what an impl of a bound of it holds its
    /// `Self` as: an iterator handed as the runtime's view is that view to each impl.
    pub(in crate::generics) fn hold(&mut self, stand_in: StandIn) {
        self.stand_ins.retain(|known| known.param != stand_in.param);
        self.stand_ins.push(stand_in);
    }

    /// How the callee holds a value of `declared`, where it is a parameter it holds as another
    /// type.
    pub(crate) fn stand_in(&self, declared: &Type) -> Option<&StandIn> {
        let Type::Parameter(param) = declared else {
            return None;
        };
        self.stand_ins
            .iter()
            .find(|stand_in| stand_in.param == *param)
    }

    /// What the callee holds a value of `declared` as, where it is a projection the selected impl
    /// gives a type of the callee's for.
    pub(crate) fn declared_value(&self, declared: &Type) -> Option<&Type> {
        self.declared
            .iter()
            .find(|(projection, _)| projection == declared)
            .map(|(_, value)| value)
    }

    /// The value of the program's the call hands as `param`, where it hands one.
    pub(in crate::generics) fn program(&self, param: &GenericParamId) -> Option<&ProgramCallable> {
        self.programs.iter().find(|program| program.param == *param)
    }

    pub(crate) fn instantiated(&self, declared: &Type) -> Type {
        let mut instantiated = substituted(declared, &self.params, &self.arguments);
        // A projection known as another projection, which an impl's associated type naming its
        // parameter's is, is followed to what that one is known as.
        for _ in 0..=self.normalized.len() {
            let replaced = instantiated.replaced(&|part| {
                self.normalized
                    .iter()
                    .find(|(projection, _)| projection == part)
                    .map(|(_, known)| known.clone())
            });
            if replaced == instantiated {
                break;
            }
            instantiated = replaced;
        }
        instantiated
    }

    /// Adds to what is known each projection the types of a call of `callee` name that the caller
    /// knows the type of: what it hands, of `argument_types`, and what it is given are written
    /// with the type in the projection's place.
    pub(in crate::generics) fn know_types(
        &mut self,
        callee: &Callee<'_>,
        argument_types: &[&Type],
    ) {
        let handed = callee
            .params
            .iter()
            .map(|declared| &**declared)
            .zip(argument_types.iter().copied());
        for (declared, known) in handed.chain(callee.given.map(|given| (callee.output, given))) {
            self.know(declared, known);
        }
    }

    /// Adds to what is known each projection `declared`, a type of the callee's, names, where
    /// `known` is the type it is at this call.
    pub(super) fn know(&mut self, declared: &Type, known: &Type) {
        let instantiated = self.instantiated(declared);
        let projections = projections(&instantiated);
        if projections.is_empty() {
            return;
        }
        let mut found = vec![None; projections.len()];
        matched(&instantiated, known, &projections, &mut found);
        for (projection, known) in projections.into_iter().zip(found) {
            if let Some(known) = known
                && known != projection
            {
                self.normalized.push((projection, known));
            }
        }
    }

    /// The callable an `AssertUnwindSafe` holds, where `declared` is a parameter of `asserted`
    /// the call instantiates at one of a callable that tracks no caller.
    pub(in crate::generics) fn asserted_callable(&self, declared: &Type) -> Option<Type> {
        let Type::Parameter(param) = declared else {
            return None;
        };
        if !self.asserted.contains(param) {
            return None;
        }
        let Type::Std(StdType::AssertUnwindSafe, held) = self.instantiated(declared) else {
            return None;
        };
        let function = held.into_iter().next()?;
        (matches!(function, Type::Function { .. }) && !tracks(&function)).then_some(function)
    }
}

impl SwiftCodegen<'_> {
    /// Adds to what `instantiation` knows each projection the signature a callee calls one of its
    /// parameters by names, which the signature of the function the call hands says.
    pub(in crate::generics) fn know_called(&self, instantiation: &mut Instantiation) {
        for erased in instantiation.erased.clone() {
            let handed = instantiation.instantiated(&Type::Parameter(erased.param));
            let Some((params, output)) = self.called_signature(&handed) else {
                continue;
            };
            for (declared, known) in erased.params.iter().zip(&params) {
                instantiation.know(declared, known);
            }
            instantiation.know(&erased.output, &output);
        }
    }
}

/// Each projection `ty` names, outermost first.
pub(crate) fn projections(ty: &Type) -> Vec<Type> {
    let found = std::cell::RefCell::new(Vec::new());
    ty.replaced(&|part| {
        if matches!(part, Type::Projection { .. }) {
            let mut found = found.borrow_mut();
            if !found.contains(part) {
                found.push(part.clone());
            }
            return Some(part.clone());
        }
        None
    });
    found.into_inner()
}
