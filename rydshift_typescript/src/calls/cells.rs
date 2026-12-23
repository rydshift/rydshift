//! `Rc`, `Cell`, `RefCell` and the guards a `RefCell` hands out.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::place::nullish::may_be_nullish;
use super::super::runtime::RuntimeValue;
use super::super::runtime::cells::{CellMember, GuardMember, PeekMutMember};
use super::super::runtime::javascript::RcField;
use super::super::runtime::javascript::ReferenceField;
use super::super::types::boxed::boxed_mutable_reference;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn cell_call(
        &self,
        function: CellFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // What the pointer or the cell the function is called on holds.
        let held = arguments
            .first()
            .and_then(|receiver| match receiver.ty.peel_references() {
                Type::Std(_, held) => held.first(),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Parameter(_)
                | Type::Projection { .. } => None,
            });
        // A mutable borrow of what is held is a reference object for a value-like type and
        // the object itself otherwise; the runtime has a member for each.
        let through_reference = held.is_some_and(|held| self.reference_is_boxed(held));
        let by_reference = |reference: CellMember, object: CellMember| {
            if through_reference { reference } else { object }
        };
        let (namespace, member) = match function {
            CellFunction::RcNew => (RuntimeValue::Rc, CellMember::New),
            CellFunction::RcStrongCount => (RuntimeValue::Rc, CellMember::StrongCount),
            CellFunction::RcWeakCount => (RuntimeValue::Rc, CellMember::WeakCount),
            CellFunction::RcDowngrade => (RuntimeValue::Rc, CellMember::Downgrade),
            CellFunction::RcPtrEq => (RuntimeValue::Rc, CellMember::PtrEq),
            CellFunction::RcGetMut => (
                RuntimeValue::Rc,
                by_reference(CellMember::GetMutRef, CellMember::GetMut),
            ),
            CellFunction::RcMakeMut => (
                RuntimeValue::Rc,
                by_reference(CellMember::MakeMutRef, CellMember::MakeMut),
            ),
            CellFunction::RcIntoInner => (
                RuntimeValue::Rc,
                if held.is_some_and(may_be_nullish) {
                    CellMember::IntoInnerBoxed
                } else {
                    CellMember::IntoInner
                },
            ),
            CellFunction::WeakNew => (RuntimeValue::Weak, CellMember::New),
            CellFunction::WeakUpgrade => (RuntimeValue::Weak, CellMember::Upgrade),
            CellFunction::CellNew => (RuntimeValue::Cell, CellMember::New),
            CellFunction::CellGet => (RuntimeValue::Cell, CellMember::Get),
            CellFunction::CellSet => (RuntimeValue::Cell, CellMember::Set),
            CellFunction::CellTake => (RuntimeValue::Cell, CellMember::Take),
            CellFunction::RefCellNew => (RuntimeValue::RefCell, CellMember::New),
            CellFunction::RefCellBorrow => (RuntimeValue::RefCell, CellMember::Borrow),
            CellFunction::RefCellBorrowMut => (RuntimeValue::RefCell, CellMember::BorrowMut),
            CellFunction::RefCellIntoInner => (RuntimeValue::RefCell, CellMember::IntoInner),
            CellFunction::RefCellReplace => (RuntimeValue::RefCell, CellMember::Replace),
            CellFunction::RefCellReplaceWith => (
                RuntimeValue::RefCell,
                by_reference(CellMember::ReplaceWithRef, CellMember::ReplaceWith),
            ),
            CellFunction::RefCellTake => (RuntimeValue::RefCell, CellMember::Take),
            // The closure takes what the guard holds and borrows a part of it; each end is a
            // reference object or the object itself.
            CellFunction::RefMutMap => {
                let to_reference = matches!(
                    output,
                    Type::Std(_, projected)
                        if projected.first().is_some_and(|part| self.reference_is_boxed(part))
                );
                (
                    RuntimeValue::BorrowRefMut,
                    match (through_reference, to_reference) {
                        (true, true) => CellMember::MapRef,
                        (false, false) => CellMember::MapObject,
                        (false, true) => CellMember::MapObjectToRef,
                        (true, false) => CellMember::MapRefToObject,
                    },
                )
            }
            CellFunction::MutexGetMut => (
                RuntimeValue::Mutex,
                by_reference(CellMember::GetMutRef, CellMember::GetMut),
            ),
            CellFunction::CellGetMut => (
                RuntimeValue::Cell,
                by_reference(CellMember::GetMutRef, CellMember::GetMut),
            ),
            // The `&mut` is a reference object or the object itself, which the runtime tells apart.
            CellFunction::CellFromMut => (RuntimeValue::Cell, CellMember::FromMut),
            CellFunction::RwLockGetMut => (
                RuntimeValue::RwLock,
                by_reference(CellMember::GetMutRef, CellMember::GetMut),
            ),
            CellFunction::RcDeref => {
                let Some(value) = values.next() else {
                    return self.rejected(span, "rydshift: dereference without a value");
                };
                // An object lies where the counted pointer's allocation holds it.
                let value = match arguments.first() {
                    Some(counted) if held.is_some_and(|held| !self.held_by_value(held)) => {
                        match self.guarded_place(value, counted) {
                            Ok(object) => return object,
                            Err(value) => value,
                        }
                    }
                    Some(_) | None => value,
                };
                return js.member(value, RcField::Value.as_str());
            }
            CellFunction::RefDeref | CellFunction::RefMutDeref => {
                let Some(value) = values.next() else {
                    return self.rejected(span, "rydshift: dereference without a value");
                };
                // An object a cell's guard lends lies where the cell's value does.
                let value = match arguments.first() {
                    Some(guard) if held.is_some_and(|held| !self.held_by_value(held)) => {
                        match self.guarded_place(value, guard) {
                            Ok(object) => return object,
                            Err(value) => value,
                        }
                    }
                    Some(_) | None => value,
                };
                return js.member(value, GuardMember::Value.as_str());
            }
        };
        // `make_mut` clones a shared value and `take` leaves a default: each takes the record.
        let mut operands: Vec<_> = values.collect();
        for proof in impls {
            let Some(record) = self.trait_record(proof, span) else {
                return js.undefined();
            };
            operands.push(record);
        }
        if function == CellFunction::CellSet {
            operands.extend(held.and_then(|held| self.drop_function(held)));
        }
        js.call(self.runtime_member(namespace, member.as_str()), operands)
    }

    /// `DerefMut::deref_mut` on `operand`, whose result has type `output`. A `RefMut` is itself
    /// the reference when the value it guards is written through a reference object, and gives
    /// the value otherwise; a heap's `PeekMut` is that guard once it sets the rest of the heap
    /// aside, and an `AssertUnwindSafe` lends its field. Every other standard `DerefMut` is the
    /// value it is called on.
    pub(crate) fn deref_mut(
        &self,
        operand: Option<&Expression>,
        value: JsExpression<'a>,
        output: &Type,
    ) -> JsExpression<'a> {
        let operand_ty = operand.map(|operand| operand.ty.peel_references());
        // What a cell's guard lends lies where the cell's value does.
        let value = match operand {
            Some(guard) => match self.guarded_place(value, guard) {
                Ok(lent) => return lent,
                Err(value) => value,
            },
            None => value,
        };
        let value = if matches!(operand_ty, Some(Type::Std(StdType::PeekMut, _))) {
            self.js.call(
                self.runtime_member(RuntimeValue::PeekMut, PeekMutMember::Place.as_str()),
                [value],
            )
        } else {
            value
        };
        let guarded = matches!(
            operand_ty,
            Some(Type::Std(
                StdType::RefMut
                    | StdType::MutexGuard
                    | StdType::RwLockWriteGuard
                    | StdType::PeekMut,
                _
            ))
        );
        let through_reference = matches!(
            output,
            Type::Reference { mutable: true, pointee } if boxed_mutable_reference(pointee, self.index)
        );
        // An `AssertUnwindSafe` lends what it holds at `0`, through a reference object onto
        // that field where the value is value-like.
        if matches!(operand_ty, Some(Type::Std(StdType::AssertUnwindSafe, _))) {
            return if through_reference {
                self.js.call(
                    self.runtime(RuntimeValue::FieldRef),
                    [value, self.js.number(0.0)],
                )
            } else {
                self.js.member(value, "0")
            };
        }
        // A buffer of vectored io lends the bytes it views, which the place of it holds.
        if matches!(operand_ty, Some(Type::Std(StdType::IoSliceMut, _)))
            && operand.is_some_and(|held| {
                matches!(&held.ty, Type::Reference { mutable: true, pointee } if self.reference_is_boxed(pointee))
            })
        {
            return self.js.member(value, ReferenceField::Value.as_str());
        }
        if guarded && !through_reference {
            self.js.member(value, GuardMember::Value.as_str())
        } else {
            value
        }
    }
}
