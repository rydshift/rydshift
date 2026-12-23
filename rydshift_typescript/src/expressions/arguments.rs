//! The arguments of a call of a function of the crate, as the function takes them.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::index::FunctionDeclaration;
use super::super::runtime::RuntimeValue;
use super::super::runtime::vec::VecMethod;
use super::addressed::signatures::Slot;
use super::construction::mutable_slice_source;
use super::program_callables::borrows::Keeping;
use super::program_callables::{Called, Turning};

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, the argument at `index` of a call of `callee`: a hasher of the crate's as the
    /// runtime's, and a vector or an array borrowed mutably as a slice as a view of all of it.
    pub(super) fn function_argument(
        &self,
        value: JsExpression<'a>,
        index: usize,
        argument: &Expression,
        call: &Call,
        callee: &FunctionDeclaration<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(declared) = callee.function.parameter_type(index) else {
            return value;
        };
        let value = self.hasher_argument(value, &declared, argument, call, callee, span);
        let callable = self
            .callable_parameter_type(&declared, callee.parent_generics, &callee.function.generics)
            .is_some();
        // A borrow of a type parameter generic code takes as a function.
        let lent_callable = matches!(declared.as_ref(), Type::Reference { pointee, .. }
            if self
                .callable_parameter_type(pointee, callee.parent_generics, &callee.function.generics)
                .is_some());
        let turning = Turning::Callables(Called {
            call,
            generics: (callee.parent_generics, &callee.function.generics),
        });
        // The function's own type says what it takes: an impl's names the slice its trait does not.
        let value = match callee.function.parameter_types().get(index) {
            Some(own) => {
                self.keeps_changed(
                    |parameter| self.addressed.signature_holds(callee.function, parameter),
                    own,
                    &argument.ty,
                );
                let value = self.laid_operand(value, (own, &argument.ty), (span, index));
                let kept = self.signature_ref(callee.function, Slot::Parameter(index), own);
                self.plain_cow(value, own, &argument.ty, kept)
            }
            None => value,
        };
        let value = match &argument.ty {
            ty if callable
                && self.callable_borrow(ty)
                && Self::keeping(callee, index, &declared) == Keeping::Keeps =>
            {
                self.program_callable(value, ty, call.callable_proofs(), span)
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if callable && self.reference_is_boxed(pointee) => {
                self.borrowed_function(value, &argument.ty)
            }
            // An object whose trait has a function supertrait is the function it holds, and a
            // borrow of one the function, which generic code calls through the borrow.
            ty if (callable || lent_callable) && self.callable_object(ty) => {
                self.object_function(value)
            }
            // A value of a type of the program's that implements a function trait is the
            // function generic code takes, there or inside what holds it.
            ty if callable => self.program_callable(value, ty, call.callable_proofs(), span),
            ty if self.holds_turned(&declared, ty, turning) => {
                self.program_callables_in(value, &declared, ty, turning, span)
            }
            ty => self.lent_references(value, Some(&declared), ty, span),
        };
        if !matches!(
            declared.as_ref(),
            Type::Reference { mutable: true, pointee }
                if matches!(pointee.peel_references(), Type::Slice(_))
        ) || !(matches!(
            argument.ty.peel_references(),
            Type::Std(StdType::Vec, _) | Type::Array { .. }
        ) || mutable_slice_source(argument))
        {
            return value;
        }
        let name = self.spill("slice", value, &argument.ty);
        let length = self.js.call(
            self.runtime_member(RuntimeValue::Vec, VecMethod::Len.as_str()),
            [self.js.ident(&name)],
        );
        self.js.call(
            self.runtime_member(RuntimeValue::Vec, VecMethod::SliceMut.as_str()),
            [self.js.ident(&name), self.js.number(0.0), length],
        )
    }
}
