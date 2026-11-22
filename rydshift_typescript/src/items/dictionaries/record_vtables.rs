//! The vtable types of the trait objects of the standard library's reading and hashing traits:
//! the record of the object's trait over the value it erases, spread and by name, a buffered
//! reader's record of `Read` by name too, and the glue that drops the value.

use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{TraitObject, Type};

use crate::TsCodegen;
use crate::runtime::trait_records::TraitRecordMember;

impl<'a> TsCodegen<'_, 'a> {
    /// The vtable type of `object`, an object of `held`, one of `Read`, `BufRead`, `Seek`,
    /// `Hasher` and `BuildHasher`; `None` for any other.
    pub(super) fn record_object_vtable_type(
        &self,
        object: &TraitObject,
        held: StdTrait,
    ) -> Option<TSType<'a>> {
        let member = if held == StdTrait::IoRead {
            TraitRecordMember::IoRead
        } else if held == StdTrait::BufRead {
            TraitRecordMember::BufRead
        } else if held == StdTrait::Seek {
            TraitRecordMember::Seek
        } else if held == StdTrait::Hasher {
            TraitRecordMember::Hasher
        } else if held == StdTrait::BuildHasher {
            TraitRecordMember::BuildHasher
        } else {
            return None;
        };
        let erased = TraitRef {
            trait_id: TraitId::Std(held),
            self_ty: Type::TraitObject(Box::new(object.clone())),
            arguments: object.arguments.clone(),
        };
        // The object's records take whatever value it was made of.
        self.erased_objects
            .borrow_mut()
            .push(erased.self_ty.clone());
        let own = || self.std_dictionary_type(&erased);
        let mut keyed = vec![(member.as_str().to_string(), own(), true)];
        if held == StdTrait::BufRead {
            let read = TraitRef {
                trait_id: TraitId::Std(StdTrait::IoRead),
                ..erased.clone()
            };
            keyed.push((
                TraitRecordMember::IoRead.as_str().to_string(),
                self.std_dictionary_type(&read),
                true,
            ));
        }
        let vtable = self.js.ty_intersection(vec![
            own(),
            self.js.ty_object(keyed),
            self.dyn_runtime_members(),
        ]);
        let _erased = self.erased_objects.borrow_mut().pop();
        Some(vtable)
    }
}
