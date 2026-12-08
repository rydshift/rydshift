//! The proofs the driver made of the methods of an object a body's values hold, found by the
//! object a back end writes at the caller's types. The driver names what a standard iterator owns
//! beside what it yields only where that has glue, so an iterator of a type parameter names its
//! item twice where the type the caller instantiates it at, a closure owning nothing with glue,
//! is named once: the two are the same type once a part with no glue named again is left out.

use rydshift_ir::body::ObjectProofs;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{TraitObject, Type, Tys};

use crate::SwiftCodegen;
use crate::drops::Glue;

impl SwiftCodegen<'_> {
    /// The entry of `entries` that proves the methods of `object`, of the caller's types.
    pub(crate) fn proved_object<'entry>(
        &self,
        entries: &'entry [ObjectProofs],
        object: &TraitObject,
    ) -> Option<&'entry ObjectProofs> {
        let wanted = self.owned_once(&Type::TraitObject(Box::new(object.clone())));
        entries.iter().find(|entry| {
            entry.object == *object
                || self.owned_once(&Type::TraitObject(Box::new(entry.object.clone()))) == wanted
        })
    }

    /// `ty` with each part of a standard iterator's type that has no glue and is named again
    /// left out.
    fn owned_once(&self, ty: &Type) -> Type {
        ty.replaced(&|part| {
            let Type::Std(
                kind @ (StdType::Iterated(_) | StdType::Iterator | StdType::Peekable),
                arguments,
            ) = part
            else {
                return None;
            };
            let mut kept: Vec<Type> = Vec::new();
            for argument in arguments {
                let argument = self.owned_once(argument);
                if !(kept.contains(&argument) && self.glue(&argument) == Glue::Nothing) {
                    kept.push(argument);
                }
            }
            Some(Type::Std(*kind, Tys::new(kept)))
        })
    }
}
