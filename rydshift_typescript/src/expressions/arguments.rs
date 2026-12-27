//! The arguments of a call of a function of the crate, as the function takes them.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, Proof};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::index::FunctionDeclaration;
use super::super::runtime::RuntimeValue;
use super::super::runtime::vec::VecMethod;
use super::access::without_copy;
use super::addressed::signatures::Slot;
use super::construction::mutable_slice_source;
use super::program_callables::borrows::Keeping;
use super::program_callables::{Called, Turning};

/// Whether `ty` is a guard of the standard library's, an object that is the reference to what it
/// lends.
fn guard(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Std(
            StdType::Ref
                | StdType::RefMut
                | StdType::MutexGuard
                | StdType::RwLockReadGuard
                | StdType::RwLockWriteGuard
                | StdType::PeekMut,
            _
        )
    )
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, `argument` compiled, handed as `declared`: a `&mut` of a guard handed as one of a
    /// type parameter is the reference to where the guard lies, which generic code tells apart from
    /// the guard, itself a reference. A temporary's is a cell of its own, as only the borrow reaches it.
    fn lent_guard(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        argument: &Expression,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (
            Type::Reference {
                mutable: true,
                pointee: parameter,
            },
            Type::Reference {
                mutable: true,
                pointee: lent,
            },
        ) = (declared, &argument.ty)
        else {
            return value;
        };
        if !matches!(**parameter, Type::Parameter(_) | Type::Projection { .. }) || !guard(lent) {
            return value;
        }
        match &without_copy(argument).kind {
            ExpressionKind::Borrow { place, .. }
                if matches!(without_copy(place).kind, ExpressionKind::Local(_)) =>
            {
                self.boxed_mutable_borrow(argument, span)
            }
            _ => self.js.call(self.runtime(RuntimeValue::CellRef), [value]),
        }
    }
    /// `value`, of `handed`, as `function` holds what it declares `declared`, handed it at `site`, the
    /// span of the call, or of the value the function is made, and the argument's position: a
    /// slice laid out where the function keeps its place, and a `Cow` as the function's own.
    pub(super) fn taken_as_declared(
        &self,
        value: JsExpression<'a>,
        function: &Function,
        (declared, handed): (&Type, &Type),
        proofs: &[Proof],
        site: (SpanId, usize),
    ) -> JsExpression<'a> {
        let types = (declared, handed);
        let value = self.laid_operand(value, types, site);
        let kept = self.signature_ref(function, Slot::Parameter(site.1), declared);
        let value = self.plain_cow(value, declared, handed, kept);
        let value = self.handed_apart(value, function, types, kept, site);
        let value = self.handed_kept_cow(value, function, types, kept, site);
        self.witnessed_cow(value, types, (proofs, kept), site)
    }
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
                let value = self.taken_as_declared(
                    value,
                    callee.function,
                    (&**own, &argument.ty),
                    &call.proofs,
                    (span, index),
                );
                self.lent_guard(value, own, argument, span)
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
        // What a function gives generic code holds each pinned `Cow` as that code keeps one.
        let taken = self.callable_parameter_type(
            declared.peel_references(),
            callee.parent_generics,
            &callee.function.generics,
        );
        let value =
            match taken.and_then(|taken| self.kept_function(taken, &argument.ty, &call.proofs)) {
                Some((taken, function)) => {
                    self.handed_within_cows(value, (&taken, &function), &call.proofs, (span, index))
                }
                None => value,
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
        let name = self.temp("slice");
        let held = self.kept_argument_type((&declared, &argument.ty), &call.proofs);
        self.push(self.js.let_decl(&name, Some(held), Some(value), true));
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
