//! A `&mut` of a function handed to generic code that takes it as a function: the function that
//! calls what the borrow's place holds, which carries the borrow. One handed alone to a call that
//! keeps nothing of it is the function itself, which its place cannot hold another of meanwhile.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::{Called, Turning};
use crate::index::FunctionDeclaration;
use crate::runtime::RuntimeValue;
use crate::runtime::javascript::ReferenceField;

/// What generic code does with a value it takes as a function.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::expressions) enum Keeping {
    /// It may give it back, or leave it in something the caller lent.
    Keeps,
    CallsOnly,
}

impl<'a> TsCodegen<'_, 'a> {
    /// The function `value`, a borrow of one of `ty`, reaches through each borrow.
    pub(in crate::expressions) fn borrowed_function(
        &self,
        mut value: JsExpression<'a>,
        mut ty: &Type,
    ) -> JsExpression<'a> {
        while let Type::Reference { mutable, pointee } = ty {
            if self.generic_reference(ty) {
                value = self.js.call(self.runtime(RuntimeValue::Deref), [value]);
            } else if *mutable && self.reference_is_boxed(pointee) {
                value = self.js.member(value, ReferenceField::Value.as_str());
            }
            ty = pointee;
        }
        value
    }

    /// Whether `ty` is a `&mut` whose place holds a function, through any number of borrows.
    pub(in crate::expressions) fn callable_borrow(&self, ty: &Type) -> bool {
        matches!(ty, Type::Reference { mutable: true, pointee }
            if self.reference_is_boxed(pointee) && self.reaches_function(pointee))
    }

    /// Whether `ty`, behind its references, is a function, a callable of a type parameter or a box of either.
    pub(crate) fn reaches_function(&self, ty: &Type) -> bool {
        match ty.peel_references() {
            Type::Function { .. } => true,
            Type::Parameter(parameter) => self.callable_parameters.borrow().contains_key(parameter),
            Type::Std(StdType::Box, held) => {
                held.first().is_some_and(|held| self.reaches_function(held))
            }
            _ => false,
        }
    }

    /// What `callee` does with what it declares as `declared`, its argument at `index`: it may
    /// keep one whose type parameter another of its parameters or its output names.
    pub(in crate::expressions) fn keeping(
        callee: &FunctionDeclaration<'_>,
        index: usize,
        declared: &Type,
    ) -> Keeping {
        let Type::Parameter(parameter) = declared else {
            return Keeping::Keeps;
        };
        let names = |ty: &Type| {
            let mut found = Vec::new();
            ty.collect_parameters(&mut found);
            found.contains(parameter)
        };
        let elsewhere = callee
            .function
            .parameter_types()
            .iter()
            .enumerate()
            .any(|(position, ty)| position != index && names(ty));
        if elsewhere || names(&callee.function.output) {
            Keeping::Keeps
        } else {
            Keeping::CallsOnly
        }
    }

    /// Whether a call of `callee` hands it, of arguments of the types `given`, a `&mut` of a
    /// function made a function that carries it, whose type the callee's parameter does not show.
    pub(in crate::expressions) fn carries_borrowed_callables<'t>(
        &self,
        callee: &FunctionDeclaration<'_>,
        given: impl IntoIterator<Item = &'t Type>,
        called: Called<'_>,
    ) -> bool {
        let (parent, own) = called.generics;
        callee
            .function
            .parameter_types()
            .iter()
            .zip(given)
            .enumerate()
            .any(|(index, (declared, given))| {
                let direct = self
                    .callable_parameter_type(declared, parent, own)
                    .is_some();
                if direct && self.callable_borrow(given) {
                    return Self::keeping(callee, index, declared) == Keeping::Keeps;
                }
                self.holds_turned(declared, given, Turning::Callables(called))
            })
    }
}
