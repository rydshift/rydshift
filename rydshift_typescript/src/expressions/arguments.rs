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
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::vec::VecMethod;
use super::construction::mutable_slice_source;
use super::program_callables::borrows::Keeping;
use super::program_callables::{Called, Turning};
use crate::types::lending::stepped;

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
        let value = self.unsized_argument(value, &declared, &argument.ty);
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
        let value = match &argument.ty {
            ty if callable
                && self.callable_borrow(ty)
                && Self::keeping(callee, index, &declared) == Keeping::Keeps =>
            {
                self.program_callable(value, ty, call.callable_proofs(), span)
            }
            ty if callable && self.generic_reference(ty) => {
                self.js.call(self.runtime(RuntimeValue::Deref), [value])
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if callable && self.reference_is_boxed(pointee) => {
                self.js.member(value, ReferenceField::Value.as_str())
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
            ty if self.lent_to_stepped(&declared, ty, callee) => {
                self.js.call(self.runtime(RuntimeValue::Lent), [value])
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

    /// Whether `handed`, a `&mut` the caller holds as a reference object, is of what `callee`
    /// declares an iterator or a hasher, which is lent as itself (`lent_itself`).
    fn lent_to_stepped(
        &self,
        declared: &Type,
        handed: &Type,
        callee: &FunctionDeclaration<'_>,
    ) -> bool {
        let (
            Type::Reference {
                mutable: true,
                pointee: referent,
            },
            Type::Reference {
                mutable: true,
                pointee: held,
            },
        ) = (declared, handed)
        else {
            return false;
        };
        self.reference_is_boxed(held)
            && callee
                .parent_generics
                .into_iter()
                .chain([&callee.function.generics])
                .flat_map(|generics| &generics.bounds)
                .any(|bound| stepped(bound.trait_id) && bound.self_ty == **referent)
    }

    /// `value`, the pair of a struct of the crate's that holds a trait object in its last field
    /// with the vtable, as the struct itself where the callee declares that struct generic over
    /// what is unsized there, as a `Deref` of `Wrap<T: ?Sized>` does: its code reads the struct's
    /// fields, the last one the pair of what it holds with the vtable.
    fn unsized_argument(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        handed: &Type,
    ) -> JsExpression<'a> {
        let (handed, declared) = (handed.peel_references(), declared.peel_references());
        let (Type::Adt(symbol, arguments, constants), Type::Adt(declared_symbol, ..)) =
            (handed, declared)
        else {
            return value;
        };
        if symbol != declared_symbol
            || self.unsized_field(declared).is_some()
            || self.unsized_field(handed).is_none()
        {
            return value;
        }
        let Some((adt, variant)) = self
            .index
            .adt(*symbol)
            .and_then(|adt| Some((adt, adt.fields()?.variants.first()?)))
        else {
            return value;
        };
        let pair = self.spill("held", value, handed);
        self.unsized_view(adt, (arguments, constants), variant, &|| {
            self.js.ident(&pair)
        })
    }
}
