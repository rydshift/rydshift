//! `Rc`, `Cell`, `RefCell` and the guards a `RefCell` hands out.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::place::may_be_nullish;
use super::super::runtime::RuntimeValue;
use super::super::runtime::cells::{CellMember, GuardMember};
use super::super::runtime::javascript::RcField;
use super::super::types::boxed_mutable_reference;
use crate::ir::call::Proof;
use crate::ir::expression::Expression;
use crate::ir::std_item::StdType;
use crate::ir::std_item::cell::CellFunction;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn cell_call(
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
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(_, _)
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
            CellFunction::RcDeref => {
                let Some(value) = values.next() else {
                    return self.rejected(span, "rydshift: dereference without a value");
                };
                return js.member(value, RcField::Value.as_str());
            }
            CellFunction::RefDeref | CellFunction::RefMutDeref => {
                let Some(value) = values.next() else {
                    return self.rejected(span, "rydshift: dereference without a value");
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
        js.call(self.runtime_member(namespace, member.as_str()), operands)
    }

    /// `DerefMut::deref_mut` on `operand`, whose result has type `output`. A `RefMut` is itself
    /// the reference when the value it guards is written through a reference object, and gives
    /// the value otherwise. Every other standard `DerefMut` is the value it is called on.
    pub(in crate::codegen::typescript) fn deref_mut(
        &self,
        operand: Option<&Expression>,
        value: JsExpression<'a>,
        output: &Type,
    ) -> JsExpression<'a> {
        let guarded = operand.is_some_and(|operand| {
            matches!(
                operand.ty.peel_references(),
                Type::Std(
                    StdType::RefMut | StdType::MutexGuard | StdType::RwLockWriteGuard,
                    _
                )
            )
        });
        let through_reference = matches!(
            output,
            Type::Reference { mutable: true, pointee } if boxed_mutable_reference(pointee, self.index)
        );
        if guarded && !through_reference {
            self.js.member(value, GuardMember::Value.as_str())
        } else {
            value
        }
    }
}
