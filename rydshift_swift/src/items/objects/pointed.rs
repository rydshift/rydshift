//! A trait object behind a raw pointer, made of the pointer to its value.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::made::ObjectImpl;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression};
use crate::types::mutable_reference_is_object;

/// What `source` points at and the trait object `target` does, where both are raw pointers.
pub(super) fn raw_object<'ty>(
    source: &'ty Type,
    target: &'ty Type,
) -> Option<(&'ty Type, &'ty TraitObject)> {
    let (
        Type::RawPointer { pointee, .. },
        Type::RawPointer {
            pointee: object, ..
        },
    ) = (source, target)
    else {
        return None;
    };
    match object.as_ref() {
        Type::TraitObject(object) => Some((pointee, object)),
        _ => None,
    }
}

impl Lowering<'_, '_> {
    /// `pointer`, which points at the first of `pointed`, as a pointer to the object, the second.
    /// An `Rc` taken back of the pointer drops the value as the object's vtable does, so `owned`
    /// is the type whose drop glue that holds.
    pub(super) fn pointed_object(
        &mut self,
        implementation: ObjectImpl<'_>,
        pointer: SwiftExpression,
        pointed: (&Type, &TraitObject),
        owned: Option<&Type>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let making = self.object_making(implementation, pointed, owned, true, span)?;
        Some(
            Runtime::RawPointers
                .value()
                .member("unsized")
                .call_with(vec![
                    Argument {
                        label: mutable_reference_is_object(pointed.0).then(|| "object".to_owned()),
                        value: pointer,
                    },
                    Argument::unlabelled(making),
                ]),
        )
    }
}
