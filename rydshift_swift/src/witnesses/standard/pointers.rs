//! The witnesses of the standard library's for pointers: a function pointer's impls, by the
//! address the runtime's `FnPointer` holds beside its function, and a raw pointer's impls and the
//! `fmt::Pointer` of a reference, a box and a counted pointer, by the address of the object, or
//! the value an island keeps, it points at.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use crate::SwiftCodegen;
use crate::body::pointers::VALUE_ADDRESS;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::Addressing;
use crate::witnesses::{Witnessed, runtime_type};

impl SwiftCodegen<'_> {
    /// The witness of `witnessed` of `ty` where it is a function pointer's but its `Clone`, a raw
    /// pointer's, or the `fmt::Pointer` of a reference, a box or a counted pointer; `Some(None)`
    /// for any other.
    pub(super) fn pointer_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        match ty {
            Type::Function {
                captures: Captures::Pointer,
                ..
            } if matches!(
                witnessed,
                Witnessed::PartialEq
                    | Witnessed::PartialOrd
                    | Witnessed::Ord
                    | Witnessed::Hash
                    | Witnessed::Format(FmtTrait::Debug | FmtTrait::Pointer)
            ) =>
            {
                let SwiftType::Named { arguments, .. } = self.swift_type(ty, Some(span))? else {
                    self.error(
                        span,
                        "rydshift: a function pointer written as other than the runtime's `FnPointer`",
                    );
                    return None;
                };
                Some(Some(runtime_type(Runtime::FnPointerImpls, arguments)))
            }
            Type::RawPointer { pointee, .. } => {
                let witness = match witnessed {
                    Witnessed::Clone | Witnessed::Copy => {
                        runtime_type(Runtime::Copied, vec![self.swift_type(ty, Some(span))?])
                    }
                    Witnessed::PartialEq
                    | Witnessed::PartialOrd
                    | Witnessed::Ord
                    | Witnessed::Hash
                    | Witnessed::Format(FmtTrait::Debug | FmtTrait::Pointer)
                        if let Type::Slice(_) = pointee.as_ref() =>
                    {
                        Runtime::RawPointers.ty(Vec::new()).member(
                            "Thin",
                            vec![self.elements_kind(pointee, proof.layouts, 0, span)?],
                        )
                    }
                    Witnessed::PartialEq
                    | Witnessed::PartialOrd
                    | Witnessed::Ord
                    | Witnessed::Hash
                    | Witnessed::Format(FmtTrait::Debug | FmtTrait::Pointer) => {
                        self.addressed(pointee, span)?;
                        Runtime::RawPointers
                            .ty(Vec::new())
                            .member("Thin", vec![self.pointer_kind(pointee, Some(span))?])
                    }
                    Witnessed::Format(_) | Witnessed::Hasher => {
                        self.error(
                            span,
                            "rydshift: rustc selected a standard witness for a trait the type does not implement",
                        );
                        return None;
                    }
                };
                Some(Some(witness))
            }
            // Text lies where the bytes of its storage do.
            Type::Reference { pointee, .. }
                if witnessed == Witnessed::Format(FmtTrait::Pointer)
                    && matches!(pointee.as_ref(), Type::Str) =>
            {
                self.context.addresses.borrow_mut().read(&Type::Str);
                Some(Some(
                    Runtime::RawPointers
                        .ty(Vec::new())
                        .member("TextReferenced", Vec::new()),
                ))
            }
            // A slice lies where its elements do, which a `&mut` of it keeps, and a shared
            // reference where the crate reads the address (`body/addressed_references.rs`).
            Type::Reference { mutable, pointee }
                if witnessed == Witnessed::Format(FmtTrait::Pointer)
                    && matches!(pointee.as_ref(), Type::Slice(_)) =>
            {
                if !*mutable && !self.addressed_reference(ty) {
                    let mut addresses = self.context.addresses.borrow_mut();
                    addresses.read(pointee);
                    addresses.unplaced(pointee.as_ref().clone(), span);
                }
                Some(Some(self.slice_referenced(pointee, proof.layouts, span)?))
            }
            Type::Reference { pointee, .. }
                if witnessed == Witnessed::Format(FmtTrait::Pointer) =>
            {
                // A reference to the unit is one to a value held by value, though a pointer erased
                // to `*const ()` is no pointer to one.
                let addressing = match self.pointer_addressing(pointee) {
                    Some(Addressing::Erased) if matches!(pointee.as_ref(), Type::Unit) => {
                        Some(Addressing::Valued)
                    }
                    addressing => addressing,
                };
                let witness = match addressing {
                    Some(Addressing::Object) => "Referenced",
                    Some(Addressing::Kept) => "KeptReferenced",
                    // Text lies where the bytes of its storage do, as the branch above writes.
                    Some(Addressing::Text) => {
                        self.context.addresses.borrow_mut().read(pointee);
                        return Some(Some(
                            Runtime::RawPointers
                                .ty(Vec::new())
                                .member("TextReferenced", Vec::new()),
                        ));
                    }
                    Some(Addressing::Dynamic) => {
                        self.context.addresses.borrow_mut().read(pointee);
                        "DynamicReferenced"
                    }
                    // A reference to a value Swift holds by value has the address of the place it
                    // was made of where it keeps it (`body/addressed_references.rs`, a `&mut`'s
                    // `MutRef` placed where it is made); one that does not is made so by
                    // generating the crate again.
                    Some(Addressing::Valued) => {
                        let placed = match ty {
                            Type::Reference { mutable: true, .. } => {
                                self.addressed_pointee(pointee)
                            }
                            _ => self.addressed_reference(ty),
                        };
                        if !placed {
                            let mut addresses = self.context.addresses.borrow_mut();
                            addresses.read(pointee);
                            addresses.unplaced(pointee.as_ref().clone(), span);
                        }
                        "ValuedReferenced"
                    }
                    Some(Addressing::Erased) | None => {
                        self.error(span, VALUE_ADDRESS);
                        return None;
                    }
                };
                Some(Some(Runtime::RawPointers.ty(Vec::new()).member(
                    witness,
                    vec![self.swift_type(pointee, Some(span))?],
                )))
            }
            Type::Std(owner @ (StdType::Box | StdType::Rc), held)
                if witnessed == Witnessed::Format(FmtTrait::Pointer)
                    && let Some(held) = held.first() =>
            {
                let witness = if *owner == StdType::Box {
                    "Boxed"
                } else {
                    "Counted"
                };
                let pointers = || Runtime::RawPointers.ty(Vec::new());
                // A box of a function is its `Owning`, which lies where it is, or at its
                // alignment where it holds a zero-sized function.
                let function = held.is_callable_object();
                if function && *owner == StdType::Box {
                    self.box_address_read(ty, span);
                    return Some(Some(
                        pointers().member("BoxedFunction", vec![self.swift_type(ty, Some(span))?]),
                    ));
                }
                let pointee = match held {
                    _ if function => pointers()
                        .member("FunctionPointee", vec![self.swift_type(held, Some(span))?]),
                    Type::Slice(element) => pointers()
                        .member("SlicePointee", vec![self.swift_type(element, Some(span))?]),
                    Type::Str => pointers().member("StrPointee", Vec::new()),
                    Type::TraitObject(object) if matches!(object.trait_id, TraitId::User(_)) => {
                        pointers().member("ObjectPointee", vec![self.swift_type(held, Some(span))?])
                    }
                    // Another standard library's trait object is a value of Swift's, whose vtable is
                    // its concrete type's.
                    Type::TraitObject(_) => {
                        if *owner == StdType::Box {
                            self.box_address_read(ty, span);
                        }
                        pointers()
                            .member("StdObjectPointee", vec![self.swift_type(held, Some(span))?])
                    }
                    _ => {
                        if *owner == StdType::Box {
                            self.box_address_read(ty, span);
                        }
                        pointers().member("SizedPointee", vec![self.swift_type(held, Some(span))?])
                    }
                };
                Some(Some(pointers().member(witness, vec![pointee])))
            }
            _ => Some(None),
        }
    }
}

impl SwiftCodegen<'_> {
    /// The address of the box `boxed` is read at `span`: the crate is generated again knowing it
    /// reads one, so that `Box::new` makes a box of a zero-sized value at its alignment.
    fn box_address_read(&self, boxed: &Type, span: SpanId) {
        let mut addresses = self.context.addresses.borrow_mut();
        addresses.read(boxed);
        if !self.context.addressed.own().holds(boxed) {
            addresses.unplaced(boxed.clone(), span);
        }
    }
}
