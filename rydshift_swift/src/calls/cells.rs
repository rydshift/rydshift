//! `Rc`, `Weak`, `Cell`, `RefCell` and `Mutex`, and the guards of a `RefCell`'s borrows: the
//! runtime's.
//! What a `&mut` of a value is, a `MutRef` or the object itself, chooses the method that hands
//! one out or takes a closure of one.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::proof_of;
use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::{changed_in_place, mutable_reference_is_object};

/// The type a `Rc`, a `Cell`, a `RefCell`, a guard, a thread's handle or a thread's own key of
/// `ty` holds: its first type argument.
pub(super) fn held(ty: &Type) -> Option<&Type> {
    if let Type::Std(_, arguments) = ty.peel_references() {
        arguments.first()
    } else {
        None
    }
}

/// Whether a `&mut` of a value of `ty` is the value, an object of the runtime's.
fn object(ty: Option<&Type>) -> bool {
    ty.is_some_and(changed_in_place)
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn cell_call(
        &mut self,
        function: CellFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let first = arguments
            .first()
            .map(|argument| argument.ty.peel_references());
        let witness = |lowering: &Self, by: StdTrait| -> Option<SwiftExpression> {
            let Some(proof) = proof_of(&call.proofs, by) else {
                lowering.module.error(
                    span,
                    "rydshift: a function of a cell or a pointer without the impl it calls",
                );
                return None;
            };
            Some(SwiftExpression::Metatype(
                lowering.module.witness_type(proof, span)?,
            ))
        };
        let made = |lowering: &Self, ty: Option<&Type>| -> Option<SwiftExpression> {
            Some(SwiftExpression::TypeName(lowering.ty(ty?, span)?))
        };
        if function == CellFunction::WeakNew {
            return Some(made(self, Some(output))?.call(Vec::new()));
        }
        // A bounds check or another located operation in an operand consumes its own location,
        // not the cell operation's location.
        let mut values: Vec<SwiftExpression> =
            self.own_caller(|lowering| lowering.operands(arguments.iter(), out))?;
        let owned = if matches!(
            function,
            CellFunction::RefCellReplaceWith | CellFunction::RefMutMap
        ) {
            self.owned_closures(&mut values, arguments, None, Called::ByValue, span, out)?
        } else {
            Vec::new()
        };
        let mut rest = values.clone().into_iter();
        let Some(receiver) = rest.next() else {
            self.module.error(
                span,
                "rydshift: a function of a cell or a pointer without its value",
            );
            return None;
        };
        let method =
            |name: &str, handed: Vec<SwiftExpression>| receiver.clone().member(name).call(handed);
        let rest: Vec<SwiftExpression> = rest.collect();
        let made = match function {
            CellFunction::RcNew | CellFunction::CellNew | CellFunction::RefCellNew => {
                let mut held = Vec::new();
                for (value, argument) in values.into_iter().zip(arguments) {
                    held.push(self.closure_held(value, &argument.ty, span, out)?);
                }
                made(self, Some(output))?.call(held)
            }
            // The pointer or the guard, behind a `&mut` of one that is not an object, gives what it
            // holds: the place of it where a `&mut` of that is one.
            CellFunction::RcDeref | CellFunction::RefDeref | CellFunction::RefMutDeref => {
                let guard = match arguments.first().map(|argument| &argument.ty) {
                    Some(Type::Reference {
                        mutable: true,
                        pointee,
                    }) if !mutable_reference_is_object(pointee) => receiver.member("value"),
                    Some(_) | None => receiver,
                };
                if let Type::Reference {
                    mutable: true,
                    pointee,
                } = output
                    && !mutable_reference_is_object(pointee)
                {
                    guard.member("place")
                } else {
                    guard.member("value")
                }
            }
            CellFunction::RcStrongCount => made(self, first)?.member("strongCount").call(values),
            CellFunction::RcWeakCount => made(self, first)?.member("weakCount").call(values),
            CellFunction::RcPtrEq => made(self, first)?.member("ptrEq").call(values),
            CellFunction::RcDowngrade => made(self, first)?.member("downgrade").call(values),
            CellFunction::RcIntoInner => made(self, first)?.member("intoInner").call(values),
            CellFunction::RcGetMut => {
                let name = if object(first.and_then(held)) {
                    "getMutObject"
                } else {
                    "getMut"
                };
                made(self, first)?.member(name).call(values)
            }
            CellFunction::RcMakeMut => {
                let name = if object(first.and_then(held)) {
                    "makeMutObject"
                } else {
                    "makeMut"
                };
                let cloning = witness(self, StdTrait::Clone)?;
                made(self, first)?
                    .member(name)
                    .call(vec![receiver, cloning])
                    .tried()
            }
            CellFunction::WeakNew => made(self, Some(output))?.call(Vec::new()),
            CellFunction::WeakUpgrade => made(self, first)?.member("upgrade").call(values),
            CellFunction::CellGet => method("get", rest),
            CellFunction::CellSet => {
                let mut handed = rest;
                if let Some(held) = first.and_then(held)
                    && let Some(dropping) = self.glue_drop(held, span)?
                {
                    handed.push(dropping);
                    method("set", handed).tried()
                } else {
                    method("set", handed)
                }
            }
            CellFunction::CellTake | CellFunction::RefCellTake => {
                let making = witness(self, StdTrait::Default)?;
                method("take", vec![making]).tried()
            }
            CellFunction::RefCellBorrow => method("borrow", rest).tried(),
            CellFunction::RefCellBorrowMut => method("borrowMut", rest).tried(),
            CellFunction::RefCellIntoInner => method("intoInner", rest),
            CellFunction::RefCellReplace => method("replace", rest).tried(),
            CellFunction::RefCellReplaceWith => {
                let name = if object(first.and_then(held)) {
                    "replaceWithObject"
                } else {
                    "replaceWith"
                };
                method(name, rest).tried()
            }
            // The closure takes the `&mut` of the value and gives one of a part of it.
            CellFunction::RefMutMap => {
                let name = match (object(first.and_then(held)), object(held(output))) {
                    (false, false) => "map",
                    (true, false) => "mapObject",
                    (false, true) => "mapToObject",
                    (true, true) => "mapObjects",
                };
                made(self, first)?.member(name).call(values).tried()
            }
            // A cell over the place the `&mut` reaches: a slice's elements, the object, or the
            // `MutRef` the borrow is.
            CellFunction::CellFromMut => {
                let place = match arguments.first().map(|argument| &argument.ty) {
                    Some(Type::Reference {
                        mutable: true,
                        pointee,
                    }) if matches!(pointee.as_ref(), Type::Slice(_)) => receiver.member("lent"),
                    Some(Type::Reference {
                        mutable: true,
                        pointee,
                    }) if mutable_reference_is_object(pointee) => {
                        self.object_reference(receiver, pointee, span)?
                    }
                    Some(_) | None => receiver,
                };
                Runtime::Cell.value().member("fromMut").call(vec![place])
            }
            CellFunction::CellGetMut | CellFunction::MutexGetMut | CellFunction::RwLockGetMut => {
                let name = if object(first.and_then(held)) {
                    "getMutObject"
                } else {
                    "getMut"
                };
                method(name, rest)
            }
        };
        // A tracked cell operation receives its own call's location before any cleanup wraps it.
        let made = self.caller_handed(made, call, span)?;
        self.caller_consumed |= call.caller.is_some();
        self.dropping_owned_after_made(made, owned, output, span)
    }
}
