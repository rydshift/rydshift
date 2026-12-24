//! Raw pointers: either is what a `&mut` of its pointee is, or `nil`, and an `AtomicPtr` holds one
//! under the runtime's lock. Each pointer type has a kind of the runtime's, which says how its
//! pointers have addresses, if they do.

use rydshift_ir::adt::Representation;
use rydshift_ir::call::TraitId;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use crate::SwiftCodegen;
use crate::runtime::{Concurrency, Runtime};
use crate::swift::Type as SwiftType;
use crate::types::mutable_reference_is_object;

/// How pointers to a type have addresses.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Addressing {
    /// Erased to `*const ()`: the object a pointer to one was, or what keeps a pointer to a value
    /// an island keeps beside its address.
    Erased,
    /// Each the object of the runtime's it points at.
    Object,
    /// Each the `MutRef` of a value an island keeps, at the island's address of it.
    Kept,
    /// Each the `MutRef` of a value Swift holds by value, which keeps where the place it was
    /// made of lies.
    Valued,
    /// Each a trait object of the crate's, which keeps where the value it was made of lies.
    Dynamic,
    /// Each the `MutRef` of text, which lies where its first byte does.
    Text,
}

impl SwiftCodegen<'_> {
    /// What a pointer to `pointee` holds where it is not null: the `&mut` of the pointee, and of
    /// `*const ()`, a pointer erased of its type, the object it was made of.
    pub(crate) fn pointer_target(&self, pointee: &Ty, span: Option<SpanId>) -> Option<SwiftType> {
        if matches!(pointee.as_ref(), Type::Unit) {
            return Some(SwiftType::named("Swift", &["AnyObject"]));
        }
        self.swift_type(
            &Type::Reference {
                mutable: true,
                pointee: pointee.clone(),
            },
            span,
        )
    }

    /// The Swift type of a raw pointer to `pointee`.
    pub(crate) fn raw_pointer_type(&self, pointee: &Ty, span: Option<SpanId>) -> Option<SwiftType> {
        Some(SwiftType::Named {
            path: vec!["Swift".to_owned(), "Optional".to_owned()],
            arguments: vec![self.pointer_target(pointee, span)?],
        })
    }

    /// The Swift type of an `AtomicPtr` of pointers to `pointee`.
    pub(crate) fn atomic_pointer_type(
        &self,
        pointee: &Ty,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        Some(
            Runtime::Concurrency(Concurrency::RustAtomicPointer)
                .ty(vec![self.pointer_kind(pointee, span)?]),
        )
    }

    /// Whether a shared reference to `pointee` keeps the place it was made of, with its address:
    /// one to a value Swift holds by value whose address the crate reads (`body/addressed_references.rs`).
    /// The unit is such a value, though a pointer erased to `*const ()` is no pointer to one.
    pub(crate) fn addressed_pointee(&self, pointee: &Type) -> bool {
        self.context.addressed.own().holds(pointee)
            && (matches!(pointee, Type::Unit)
                || matches!(self.pointer_addressing(pointee), Some(Addressing::Valued)))
    }

    /// Whether `pointee` is a slice whose address the crate reads where an array was borrowed as
    /// it, which the array's storage then gives (`body/coercions.rs`).
    pub(crate) fn addressed_slice(&self, pointee: &Type) -> bool {
        matches!(pointee, Type::Slice(_)) && self.context.addressed.own().holds(pointee)
    }

    /// How a pointer to `pointee` has an address, if it does: a slice, a string, a future and a
    /// callable or an iterator of the standard library's, each a view or a function of Swift's,
    /// have none.
    pub(crate) fn pointer_addressing(&self, pointee: &Type) -> Option<Addressing> {
        match pointee {
            Type::Unit => Some(Addressing::Erased),
            Type::TraitObject(object) => match object.trait_id {
                TraitId::User(_) => Some(Addressing::Dynamic),
                TraitId::Std(std_trait) => crate::items::objects::placed_standard_object(std_trait)
                    .then_some(Addressing::Dynamic),
            },
            Type::Slice(_) => None,
            Type::Str => Some(Addressing::Text),
            Type::Adt(symbol, ..)
                if self
                    .context
                    .index
                    .adt(*symbol)
                    .is_some_and(|adt| matches!(adt.representation, Representation::Opaque(_))) =>
            {
                Some(Addressing::Kept)
            }
            _ if mutable_reference_is_object(pointee) => Some(Addressing::Object),
            _ => Some(Addressing::Valued),
        }
    }

    /// The runtime's kind of pointers to `pointee`.
    pub(crate) fn pointer_kind(&self, pointee: &Type, span: Option<SpanId>) -> Option<SwiftType> {
        let kinds = Runtime::RawPointers.ty(Vec::new());
        let target = || self.pointer_target(&Ty::new(pointee.clone()), span);
        Some(match self.pointer_addressing(pointee) {
            Some(Addressing::Erased) => kinds.member("Erased", Vec::new()),
            Some(Addressing::Object) => kinds.member("Objects", vec![target()?]),
            Some(Addressing::Kept) => kinds.member("Kept", vec![self.swift_type(pointee, span)?]),
            Some(Addressing::Valued) => {
                kinds.member("Valued", vec![self.swift_type(pointee, span)?])
            }
            Some(Addressing::Dynamic) => {
                kinds.member("Dynamic", vec![self.swift_type(pointee, span)?])
            }
            Some(Addressing::Text) => kinds.member("Text", Vec::new()),
            None => kinds.member("Unaddressed", vec![target()?]),
        })
    }
}
