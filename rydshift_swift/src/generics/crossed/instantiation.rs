//! What a call's instantiation knows of how the callee holds each of its types.

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::programs::ProgramCallable;
use super::{Instantiation, StandIn, tracks};
use crate::types::substituted::substituted;

impl Instantiation {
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

    pub(in crate::generics) fn instantiated(&self, declared: &Type) -> Type {
        let instantiated = substituted(declared, &self.params, &self.arguments);
        if self.normalized.is_empty() {
            return instantiated;
        }
        instantiated.replaced(&|part| {
            self.normalized
                .iter()
                .find(|(projection, _)| projection == part)
                .map(|(_, known)| known.clone())
        })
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
