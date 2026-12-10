//! `From` of a value for what holds it by `new`: a shared pointer, a cell, a lock or an atomic.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::atomic::AtomicMethod;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::atomic::AtomicMember;
use super::super::runtime::collection::CollectionMethod;

/// The runtime's namespace whose `new` makes a value of `std_type` holding a value: a shared
/// pointer, a cell or a lock.
fn holder_of(std_type: StdType) -> Option<RuntimeValue> {
    [
        (StdType::Rc, RuntimeValue::Rc),
        (StdType::Cell, RuntimeValue::Cell),
        (StdType::RefCell, RuntimeValue::RefCell),
        (StdType::Mutex, RuntimeValue::Mutex),
        (StdType::RwLock, RuntimeValue::RwLock),
    ]
    .into_iter()
    .find(|(held, _)| *held == std_type)
    .map(|(_, holder)| holder)
}

/// Whether a value of `std_type` holding a value is made by its `new`.
pub(super) fn made_by_new(std_type: StdType) -> bool {
    std_type == StdType::Atomic || holder_of(std_type).is_some()
}

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, a `source`, made the `std_type` that holds it by `new`, which `made_by_new` says
    /// it is: an atomic of an integer, of a `bool` or of a raw pointer.
    pub(super) fn held_made(
        &self,
        std_type: StdType,
        source: &Type,
        value: JsExpression<'a>,
    ) -> JsExpression<'a> {
        if let Some(holder) = holder_of(std_type) {
            return self.js.call(
                self.runtime_member(holder, CollectionMethod::New.as_str()),
                [value],
            );
        }
        if let Type::Int(integer) = source {
            self.js.call(
                self.runtime_member(
                    RuntimeValue::Atomic,
                    AtomicMember::of(AtomicMethod::New).as_str(),
                ),
                [
                    value,
                    self.runtime(RuntimeValue::of_int(*integer, self.program.integers)),
                ],
            )
        } else if matches!(source, Type::RawPointer { .. }) {
            self.js.call(
                self.runtime_member(RuntimeValue::Atomic, AtomicMember::NewPtr.as_str()),
                [value],
            )
        } else {
            self.js.call(
                self.runtime_member(RuntimeValue::Atomic, AtomicMember::NewBool.as_str()),
                [value],
            )
        }
    }
}
