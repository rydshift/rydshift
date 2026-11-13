//! The standard library's `TryFrom` impls that make an array, a borrow of one, a boxed one or an
//! `Rc` of one of a slice, a vector, a boxed slice or an `Rc` of a slice, each of exactly the
//! array's length.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{ArrayLength, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::vec::VecMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of `from`, as `to` where `to` is an array made of what `from` holds, by the
    /// runtime's member that checks its length. `Err` hands `value` back where it is no such
    /// conversion.
    pub(super) fn array_try_cast(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
        span: SpanId,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let Some((method, length)) = array_conversion(from, to) else {
            return Err(value);
        };
        let Some(length) = self.array_length(length, span) else {
            return Ok(self.js.undefined());
        };
        Ok(self.js.call(
            self.runtime_member(RuntimeValue::Vec, method.as_str()),
            [value, length],
        ))
    }
}

/// The runtime's member that makes `to`, an array of `from`'s elements, and the array's length.
fn array_conversion<'ty>(from: &Type, to: &'ty Type) -> Option<(VecMethod, &'ty ArrayLength)> {
    let slice_of = |element: &Type| matches!(from, Type::Reference { pointee, .. } if matches!(pointee.as_ref(), Type::Slice(held) if **held == *element));
    let owned_of = |element: &Type| {
        matches!(from, Type::Std(StdType::Vec, held) if held.first() == Some(element))
            || matches!(from, Type::Std(StdType::Box, held) if matches!(held.first(), Some(Type::Slice(boxed)) if **boxed == *element))
    };
    if let Type::Array { element, length } = to {
        if slice_of(element) {
            return Some((VecMethod::ArrayOfSlice, length));
        }
        if matches!(from, Type::Std(StdType::Vec, held) if held.first() == Some(element.as_ref())) {
            return Some((VecMethod::ArrayOfOwned, length));
        }
    }
    // A borrow of an array is of a borrow of a slice that is mutable where it is.
    if let Type::Reference { mutable, pointee } = to
        && let Type::Array { element, length } = pointee.as_ref()
        && slice_of(element)
        && matches!(from, Type::Reference { mutable: lent, .. } if lent == mutable)
    {
        let method = if *mutable {
            VecMethod::ArrayMutOfSlice
        } else {
            VecMethod::ArrayRefOfSlice
        };
        return Some((method, length));
    }
    // An `Rc` of an array is the `Rc` of the slice, the same allocation.
    if let Type::Std(StdType::Rc, held) = to
        && let Some(Type::Array { element, length }) = held.first()
        && matches!(from, Type::Std(StdType::Rc, shared) if matches!(shared.first(), Some(Type::Slice(part)) if **part == **element))
    {
        return Some((VecMethod::RcArrayOfSlice, length));
    }
    // A box is the value it holds.
    if let Type::Std(StdType::Box, held) = to
        && let Some(Type::Array { element, length }) = held.first()
        && owned_of(element)
    {
        return Some((VecMethod::ArrayOfOwned, length));
    }
    None
}
