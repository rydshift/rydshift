//! The address a function pointer is cast to or compared by. Swift wraps a function value anew in
//! a thunk wherever generic code takes it, the runtime's included, so the address is read from a
//! struct whose field holds the value as the code that has it does: one the module declares for
//! each place an address is read, generic at the generics of the function there.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use super::Lowering;
use crate::SwiftCodegen;
use crate::paths;
use crate::runtime::Runtime;
use crate::swift::{
    Declaration, Expression as SwiftExpression, Generic, Requirement, Type as SwiftType,
};

/// The field of a declared holder that holds the function.
const FUNCTION: &str = "function";

impl SwiftCodegen<'_> {
    /// The address of `value`, of `ty`, read where `generics` and `requirements` are in scope.
    pub(crate) fn function_address(
        &self,
        value: SwiftExpression,
        ty: &Type,
        generics: &[Generic],
        requirements: &[Requirement],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        // A function pointer holds its address.
        if matches!(
            ty,
            Type::Function {
                captures: Captures::Pointer,
                ..
            }
        ) {
            return Some(value.member("address"));
        }
        let field = self.swift_type(ty, Some(span))?;
        Some(self.held_address(value, field, generics, requirements))
    }

    /// The address of `value`, a callable held as `field`, read where `generics` and
    /// `requirements` are in scope: an `Owning`'s is the object's.
    pub(crate) fn held_address(
        &self,
        value: SwiftExpression,
        field: SwiftType,
        generics: &[Generic],
        requirements: &[Requirement],
    ) -> SwiftExpression {
        if let SwiftType::Named { arguments, .. } = &field
            && Runtime::Owning.ty(arguments.clone()) == field
        {
            return Runtime::Memory
                .value()
                .member("objectAddress")
                .call_labelled("of", value);
        }
        let mut declarations = self.addressed_functions.borrow_mut();
        let name = format!("AddressedFunction{}", declarations.len());
        declarations.push(Declaration::GenericStruct {
            name: name.clone(),
            generics: generics.to_vec(),
            conforms: Vec::new(),
            requirements: requirements.to_vec(),
            members: vec![Declaration::Stored {
                name: FUNCTION.to_owned(),
                ty: field,
            }],
        });
        let mut path = paths::namespace(self.module);
        path.push(name);
        let holder = SwiftType::Named {
            path,
            arguments: generics
                .iter()
                .map(|generic| SwiftType::named(&generic.name, &[]))
                .collect(),
        };
        Runtime::Memory.value().member("address").call_labelled(
            "of",
            SwiftExpression::TypeName(holder).call_labelled(FUNCTION, value),
        )
    }

    /// The holders the module's addresses are read from.
    pub(crate) fn addressed_function_declarations(&self) -> Vec<Declaration> {
        self.addressed_functions.take()
    }
}

impl Lowering<'_, '_> {
    /// The address of `value`, of `ty`, read in the function being lowered.
    pub(crate) fn function_address(
        &self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (generics, requirements) = match &self.machine_scope {
            Some(scope) => (scope.generics.as_slice(), scope.requirements.as_slice()),
            None => (&[][..], &[][..]),
        };
        self.module
            .function_address(value, ty, generics, requirements, span)
    }

    /// The address of `value`, a callable held as `field`, read in the function being lowered.
    pub(crate) fn held_address(&self, value: SwiftExpression, field: SwiftType) -> SwiftExpression {
        let (generics, requirements) = match &self.machine_scope {
            Some(scope) => (scope.generics.as_slice(), scope.requirements.as_slice()),
            None => (&[][..], &[][..]),
        };
        self.module
            .held_address(value, field, generics, requirements)
    }
}
