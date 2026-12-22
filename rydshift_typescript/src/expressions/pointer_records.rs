//! The records of raw pointers and function pointers, and of references, boxes and counted
//! pointers for `fmt::Pointer`: functions of the pointer type in the runtime's `Ptr`, of its
//! address and, for a trait object, its vtable or, for a slice, its length.

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::TraitId;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::trait_records::TraitRecordMember;
use super::pointers::{Addressed, VALUE_ADDRESS};

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `member` for `pointer`, one `pointed_at` gives, typed as it, with the layout
    /// of the elements `layouts` hands where it points at a slice: `None` where a pointer has no
    /// such impl, or once it is refused at `span`.
    pub(crate) fn pointer_record(
        &self,
        member: TraitRecordMember,
        pointer: &Type,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        // What an addressed reference is formatted as is its `Ref` (`format/calls.rs`).
        let formatted = match pointer {
            Type::Reference { pointee, .. }
                if self.addressed_reference(pointer)
                    && matches!(
                        member,
                        TraitRecordMember::Debug | TraitRecordMember::Pointer
                    ) =>
            {
                self.addressed_type(pointee)
            }
            _ => self.compile_type(pointer),
        };
        let made = |name: &str, handed: Vec<JsExpression<'a>>| {
            self.js.call_typed(
                self.runtime_member(RuntimeValue::Ptr, name),
                vec![formatted.clone_in(self.js.allocator())],
                handed,
            )
        };
        let record = |name: &str| made(name, Vec::new());
        if matches!(member, TraitRecordMember::Clone | TraitRecordMember::Copy) {
            return Some(record("PointerClone"));
        }
        let pointee = match pointer {
            // A shared reference to a value held by value, text among them, has the address of
            // the place it was made of where it keeps it (`addressed.rs`); one that does not is
            // made so by generating the crate again.
            Type::Reference {
                mutable: false,
                pointee,
            } if self.held_by_value(pointee)
                && !matches!(pointee.as_ref(), Type::TraitObject(_) | Type::Slice(_)) =>
            {
                if !self.addressed_reference(pointer) {
                    self.address_read(pointee);
                    self.unplaced(pointee, span);
                }
                pointee.as_ref()
            }
            // A mutable reference to a value held by value is a `Ref` made for the borrow, placed
            // where the crate reads such addresses (`addressed.rs`); one that is not is made so
            // by generating the crate again.
            Type::Reference {
                mutable: true,
                pointee,
            } if self.held_by_value(pointee)
                && !matches!(
                    pointee.as_ref(),
                    Type::TraitObject(_) | Type::Str | Type::Slice(_)
                ) =>
            {
                self.address_read(pointee);
                if !self.addressed_mutable_pointee(pointee) {
                    self.unplaced(pointee, span);
                }
                pointee.as_ref()
            }
            // Text lent to change is a string, which has no address. A slice lies where its
            // elements do.
            Type::Reference { pointee, .. }
                if self.held_by_value(pointee)
                    && !matches!(pointee.as_ref(), Type::TraitObject(_) | Type::Slice(_)) =>
            {
                self.error(span, VALUE_ADDRESS);
                return None;
            }
            Type::RawPointer { pointee, .. } | Type::Reference { pointee, .. } => pointee.as_ref(),
            // A function is an object of its own, whose address `fn_addr_eq` compares.
            Type::Function { .. } => pointer,
            Type::Std(StdType::Rc, held) => {
                return Some(record(match held.first() {
                    Some(held) if callable_object(held) => "CountedCallablePointer",
                    Some(Type::TraitObject(_)) => "CountedDynPointer",
                    Some(Type::Slice(_)) => "CountedSlicePointer",
                    Some(Type::Str) => "CountedStrPointer",
                    _ => "CountedPointer",
                }));
            }
            // A box of a value held by value is a cell where the crate reads its address, and one
            // of a closure is the function: each lies in the object it is, and one of a
            // zero-sized value at its alignment (`Ptr.boxedCell`, `Ptr.boxedObject`).
            Type::Std(StdType::Box, held) if let Some(held) = held.first() => {
                let function = callable_object(held);
                if function || self.held_by_value(held) && !matches!(held, Type::Slice(_)) {
                    self.address_read(pointer);
                    if !self.addressed.own().holds(pointer) {
                        self.unplaced(pointer, span);
                    }
                    let kind = if function { "Callable" } else { "Thin" };
                    return Some(record(&format!("{kind}{}", pointer_member(member)?)));
                }
                // A box of an object is made at its alignment where it is zero-sized.
                self.address_read(pointer);
                if !self.addressed.own().holds(pointer) {
                    self.unplaced(pointer, span);
                }
                held
            }
            _ => {
                self.error(span, "rydshift: the record of a pointer of no pointer type");
                return None;
            }
        };
        let name = pointer_member(member)?;
        // A mutable slice and a boxed one keep their elements in one array, where a shared slice
        // may be a copy of them.
        let shared = matches!(
            pointer,
            Type::RawPointer { mutable: false, .. } | Type::Reference { mutable: false, .. }
        );
        // A shared slice is a view of the elements where the crate reads the address of one, made
        // so by generating it again; any other may be a copy.
        if matches!(pointee, Type::Slice(_)) && shared {
            self.address_read(pointee);
            if !self.addressed.own().holds(pointee) {
                self.unplaced(pointee, span);
            }
        }
        if matches!(pointee, Type::Slice(_)) {
            let layout = self.site_layouts(layouts, span);
            if layout.is_empty() {
                self.error(
                    span,
                    "rydshift: the address of a slice without the layout of its elements",
                );
                return None;
            }
            return Some(made(&format!("Slice{name}"), layout));
        }
        let kind = match self.addressed(pointee, span)? {
            Addressed::Thin => "Thin",
            Addressed::Object => "Dyn",
            Addressed::Callable => "Callable",
        };
        Some(record(&format!("{kind}{name}")))
    }
}

/// The name of the record of `member` of a pointer. A pointer's `Debug` is its `fmt::Pointer`, the
/// address.
/// Whether `held` is a trait object of a function trait, which is the callable it was made of.
pub(super) fn callable_object(held: &Type) -> bool {
    matches!(
        held,
        Type::TraitObject(object)
            if matches!(
                object.trait_id,
                TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
            )
    )
}

fn pointer_member(member: TraitRecordMember) -> Option<&'static str> {
    [
        (TraitRecordMember::Debug, "Pointer"),
        (TraitRecordMember::Pointer, "Pointer"),
        (TraitRecordMember::PartialEq, "PartialEq"),
        (TraitRecordMember::PartialOrd, "PartialOrd"),
        (TraitRecordMember::Ord, "Ord"),
        (TraitRecordMember::Hash, "Hash"),
    ]
    .into_iter()
    .find_map(|(implemented, name)| (implemented == member).then_some(name))
}

/// The pointer whose record `ty` names: a raw pointer or a function pointer, behind the references
/// a call adds, and for `fmt::Pointer`, a reference, a box or a counted pointer.
pub(crate) fn pointed_at(ty: &Type, member: TraitRecordMember) -> Option<&Type> {
    // A box or a counted pointer behind the call's reference is what is formatted: the address
    // of what it holds.
    if member == TraitRecordMember::Pointer
        && let Type::Reference { pointee, .. } = ty
        && matches!(pointee.as_ref(), Type::Std(StdType::Box | StdType::Rc, _))
    {
        return Some(pointee);
    }
    let mut held = ty;
    while let Type::Reference { pointee, .. } = held
        && matches!(
            pointee.as_ref(),
            Type::Reference { .. } | Type::RawPointer { .. } | Type::Function { .. }
        )
    {
        held = pointee;
    }
    match held {
        Type::RawPointer { .. } => Some(held),
        Type::Function { .. }
            if matches!(
                member,
                TraitRecordMember::Debug
                    | TraitRecordMember::Pointer
                    | TraitRecordMember::PartialEq
                    | TraitRecordMember::PartialOrd
                    | TraitRecordMember::Ord
                    | TraitRecordMember::Hash
            ) =>
        {
            Some(held)
        }
        Type::Std(StdType::Box | StdType::Rc, _) | Type::Reference { .. }
            if member == TraitRecordMember::Pointer =>
        {
            Some(held)
        }
        _ => None,
    }
}
