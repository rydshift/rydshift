//! The standard library's `From` that clones what it borrows, makes a shared pointer of what
//! owns text or elements, or moves values into another shape.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::Proof;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_sites::{CollectionsSite, LibrarySite};
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::Type;

use super::super::runtime::RuntimeValue;
use super::super::runtime::collection::CollectionMethod;
use super::super::runtime::option_result::OptionResultMethod;
use super::super::runtime::vec::VecMethod;
use super::super::{TsCodegen, index_number};
use crate::types::boxed::boxed_mutable_reference;

impl<'a> TsCodegen<'_, 'a> {
    /// `value`, of `from`, as `to` where the conversion owns a clone of what `from` borrows, a
    /// shared pointer of what owns text or elements, a borrow of what an option holds, or the
    /// values of a tuple as an array or back. `Err` hands `value` back where it is none of them.
    pub(super) fn owned_conversion(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        if let Some(element) = cloned_element(from, to) {
            return Ok(self.cloned_elements(value, element, to, impls, layouts, span));
        }
        if let Some(element) = cow_element(from, to) {
            return Ok(self.owned_cow(value, element, to, impls, layouts, span));
        }
        // Owned text takes the text a `Cow<str>` owns or borrows, and shared text shares it.
        let owned_text = matches!(to, Type::Std(StdType::Box, held) if held.first() == Some(&Type::Str))
            || matches!(to, Type::Std(StdType::String, _));
        let shared_text =
            matches!(to, Type::Std(StdType::Rc, held) if held.first() == Some(&Type::Str));
        if matches!(from, Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str))
            && (owned_text || shared_text)
        {
            let text = self
                .js
                .call(self.runtime_member(RuntimeValue::Cow, "intoText"), [value]);
            return Ok(if shared_text {
                self.js.call(
                    self.runtime_member(RuntimeValue::Rc, CollectionMethod::New.as_str()),
                    [text],
                )
            } else {
                text
            });
        }
        // A tuple and an array of its parts contain the same values.
        if let (Type::Tuple(parts), Type::Array { element, .. }) = (from, to)
            && !parts.is_empty()
            && parts.iter().all(|part| part == &**element)
        {
            return Ok(value);
        }
        if let (Type::Array { element, .. }, Type::Tuple(parts)) = (from, to)
            && !parts.is_empty()
            && parts.iter().all(|part| part == &**element)
        {
            // Each element is there, as the array's length says: read as its element's type.
            let held = self.spill("array", value, from);
            let fields = (0..parts.len()).map(|index| {
                self.js.call(
                    self.runtime_member(RuntimeValue::Vec, VecMethod::IndexUnchecked.as_str()),
                    [self.js.ident(&held), self.js.number(index_number(index))],
                )
            });
            return Ok(JsExpression::new_ts_satisfies_expression(
                SPAN,
                self.js.array(fields),
                self.compile_type(to),
                &self.js,
            ));
        }
        if let Type::Std(StdType::Rc, held) = to
            && held.first().is_some_and(|held| shares_owned(from, held))
        {
            return Ok(self.js.call(
                self.runtime_member(RuntimeValue::Rc, CollectionMethod::New.as_str()),
                [value],
            ));
        }
        // A boxed `str` is the text a string holds.
        if matches!(to, Type::Std(StdType::Box, held) if held.first() == Some(&Type::Str))
            && matches!(from, Type::Std(StdType::String, _))
        {
            return Ok(value);
        }
        if let Some(method) = borrowed_payload(from, to) {
            let mut arguments = vec![value];
            if let (OptionResultMethod::AsMut, Type::Std(StdType::Option, payloads)) =
                (method, from.peel_references())
            {
                arguments.push(
                    self.js.bool(
                        payloads
                            .first()
                            .is_some_and(|payload| boxed_mutable_reference(payload, self.index)),
                    ),
                );
            }
            return Ok(self.js.call(
                self.runtime_member(RuntimeValue::Option, method.as_str()),
                arguments,
            ));
        }
        Err(value)
    }

    /// `to`, a vector or a boxed or shared slice of `element`s, of what `value`, a `Cow` of a
    /// slice of them, owns, or of a clone of each element it borrows.
    fn owned_cow(
        &self,
        value: JsExpression<'a>,
        element: &Type,
        to: &Type,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let record = impls
            .iter()
            .find_map(Proof::conversion_clone)
            .and_then(|proof| self.trait_record(proof, span));
        let Some(record) = record else {
            return self.rejected(
                span,
                "rydshift: a conversion that clones without the `Clone` it clones by",
            );
        };
        let glue = self
            .drop_function(element)
            .unwrap_or_else(|| self.js.undefined());
        if matches!(to, Type::Std(StdType::Vec, _)) {
            let mut arguments = vec![value, record, glue];
            arguments.extend(self.site_layouts(layouts, span).into_iter().next());
            return self
                .js
                .call(self.runtime_member(RuntimeValue::Cow, "intoVec"), arguments);
        }
        let site = if matches!(to, Type::Std(StdType::Box, _)) {
            StdPanicSite::Library(LibrarySite::BoxFromSliceElement)
        } else {
            StdPanicSite::Collections(CollectionsSite::ClonedIteratorElement)
        };
        let elements = self.js.call(
            self.runtime_member(RuntimeValue::Cow, "intoElements"),
            [value, record, glue, self.std_location(site)],
        );
        if matches!(to, Type::Std(StdType::Rc, _)) {
            self.js.call(
                self.runtime_member(RuntimeValue::Rc, CollectionMethod::New.as_str()),
                [elements],
            )
        } else {
            elements
        }
    }

    /// `to`, a vector or a boxed or shared slice of `element`s, of a clone of each element
    /// `value` borrows, made as `to_vec`, `clone_from_ref` and `from_iter_exact` make theirs.
    fn cloned_elements(
        &self,
        value: JsExpression<'a>,
        element: &Type,
        to: &Type,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let record = impls
            .iter()
            .find_map(Proof::conversion_clone)
            .and_then(|proof| self.trait_record(proof, span));
        let Some(record) = record else {
            return self.rejected(
                span,
                "rydshift: a conversion that clones without the `Clone` it clones by",
            );
        };
        let site = match to {
            Type::Std(StdType::Box, _) => StdPanicSite::Library(LibrarySite::BoxFromSliceElement),
            Type::Std(StdType::Rc, _) => {
                StdPanicSite::Collections(CollectionsSite::ClonedIteratorElement)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => {
                StdPanicSite::Collections(CollectionsSite::VecCloneElement)
            }
        };
        let glue = self
            .drop_function(element)
            .unwrap_or_else(|| self.js.undefined());
        let clones = self.js.call(
            self.runtime_member(RuntimeValue::Vec, VecMethod::ToVec.as_str()),
            [value, record, glue, self.std_location(site)],
        );
        match to {
            Type::Std(StdType::Rc, _) => self.js.call(
                self.runtime_member(RuntimeValue::Rc, CollectionMethod::New.as_str()),
                [clones],
            ),
            Type::Std(StdType::Vec, _) => self.made_vec(clones, layouts, span),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => clones,
        }
    }
}

/// The element `from`, a `Cow` of a slice, holds or clones, where `to` owns them: a vector, a
/// boxed slice or a shared slice of them.
fn cow_element<'ty>(from: &'ty Type, to: &Type) -> Option<&'ty Type> {
    let Type::Std(StdType::Cow, parts) = from else {
        return None;
    };
    let Some(Type::Slice(element)) = parts.first() else {
        return None;
    };
    let Type::Std(std_type @ (StdType::Vec | StdType::Box | StdType::Rc), held) = to else {
        return None;
    };
    let owns = if *std_type == StdType::Vec {
        held.first() == Some(&**element)
    } else {
        matches!(held.first(), Some(Type::Slice(owned)) if owned == element)
    };
    owns.then_some(&**element)
}

/// The element `from`, a borrow of a slice or an array, clones of, where `to` owns those
/// clones: a vector, a boxed slice or a shared slice of them.
fn cloned_element<'ty>(from: &'ty Type, to: &Type) -> Option<&'ty Type> {
    let Type::Reference { pointee, .. } = from else {
        return None;
    };
    let (Type::Slice(element) | Type::Array { element, .. }) = &**pointee else {
        return None;
    };
    let Type::Std(std_type @ (StdType::Vec | StdType::Box | StdType::Rc), held) = to else {
        return None;
    };
    let owns = if *std_type == StdType::Vec {
        held.first() == Some(&**element)
    } else {
        matches!(held.first(), Some(Type::Slice(owned)) if owned == element)
    };
    owns.then_some(&**element)
}

/// Whether `from` owns what a shared pointer of `held` holds, and gives it up to it: the text of
/// a string or a boxed `str`, or the elements of a vector, an array or a boxed slice.
fn shares_owned(from: &Type, held: &Type) -> bool {
    match held {
        Type::Str => {
            matches!(from, Type::Std(StdType::String, _))
                || matches!(from, Type::Std(StdType::Box, boxed) if boxed.first() == Some(&Type::Str))
        }
        Type::Slice(element) => {
            matches!(from, Type::Std(StdType::Vec, owned) if owned.first() == Some(&**element))
                || matches!(from, Type::Array { element: owned, .. } if owned == element)
                || matches!(from, Type::Std(StdType::Box, boxed) if boxed.first() == Some(held))
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => false,
    }
}

/// The option's method that makes `to`, a borrow of what an option holds, of `from`, a borrow
/// of the option.
fn borrowed_payload(from: &Type, to: &Type) -> Option<OptionResultMethod> {
    let Type::Reference { mutable, pointee } = from else {
        return None;
    };
    let Type::Std(StdType::Option, payloads) = &**pointee else {
        return None;
    };
    let Type::Std(StdType::Option, lent) = to else {
        return None;
    };
    let Some(Type::Reference {
        mutable: lent_mutable,
        pointee: lent_payload,
    }) = lent.first()
    else {
        return None;
    };
    (lent_mutable == mutable && payloads.first() == Some(&**lent_payload)).then_some(if *mutable {
        OptionResultMethod::AsMut
    } else {
        OptionResultMethod::AsRef
    })
}
