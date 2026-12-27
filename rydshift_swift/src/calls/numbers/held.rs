//! The standard library's `From` of a value as what holds it: a box, a shared pointer, a cell,
//! a lock, an option or a poll of it, and between boxed slices and text and what they hold.

use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Type as SwiftType};

impl Lowering<'_, '_> {
    /// `value`, of `source`, as `target` where `target` holds what `source` is or holds, or is
    /// it (`From<T> for T`). None where it is no such conversion; `Some(None)` where one failed.
    pub(super) fn held_conversion(
        &self,
        value: SwiftExpression,
        source: &Type,
        target: &Type,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        if source == target {
            return Some(Some(value));
        }
        let Type::Std(std_type, arguments) = target else {
            return None;
        };
        let held = arguments.first();
        let made = |value: SwiftExpression| {
            let ty = self.module.swift_type(target, Some(span))?;
            Some(SwiftExpression::TypeName(ty).call(vec![value]))
        };
        let case = |name: &str, value: SwiftExpression| {
            let ty = self.module.swift_type(target, Some(span))?;
            Some(SwiftExpression::TypeName(ty).member(name).call(vec![value]))
        };
        if held == Some(source) {
            // A closure or a trait object boxed is the runtime's own object, made otherwise.
            let boxes = !matches!(source, Type::Function { .. } | Type::TraitObject(_));
            if matches!(std_type, StdType::Box | StdType::Rc) && boxes
                || matches!(
                    std_type,
                    StdType::Cell
                        | StdType::RefCell
                        | StdType::Mutex
                        | StdType::RwLock
                        | StdType::Atomic
                )
            {
                return Some(made(value));
            }
            if *std_type == StdType::Option {
                return Some(case("some", value));
            }
            if *std_type == StdType::Poll {
                return Some(case("ready", value));
            }
        }
        if matches!(std_type, StdType::Box | StdType::Rc) {
            // Boxed or shared text of the text a borrow, a string or a box holds, and a boxed or
            // shared slice of what a vector, an array or a boxed slice gives up.
            if held == Some(&Type::Str)
                && let Some(text) = held_text(value.clone(), source)
            {
                return Some(made(text));
            }
            // A vector boxed gives up its buffer.
            if *std_type == StdType::Box
                && let (Some(Type::Slice(element)), Type::Std(StdType::Vec, elements)) =
                    (held, source)
                && elements.first() == Some(element.as_ref())
            {
                return Some(Some(value.member("boxedSlice")));
            }
            if let Some(Type::Slice(element)) = held
                && let Some(elements) = owned_elements(value.clone(), source, element)
            {
                return Some(made(SwiftExpression::Whole(Box::new(elements))));
            }
        }
        // A borrow of what an option holds, of a borrow of the option.
        if *std_type == StdType::Option
            && let Some(made) = self.borrowed_payload(value.clone(), source, held)
        {
            return Some(Some(made));
        }
        if *std_type == StdType::Vec {
            // A vector of the elements a boxed slice gives up.
            if let Type::Std(StdType::Box, boxed) = source
                && let Some(Type::Slice(element)) = boxed.first()
                && held == Some(element.as_ref())
            {
                return Some(self.vector_of(("boxed", value), target, layouts, span));
            }
            // The bytes of text, which a string gives up and a `str` is copied of.
            if held == Some(&Type::Int(IntType::U8))
                && matches!(source, Type::Std(StdType::String, _))
            {
                return Some(Some(value.member("intoBytes").call(Vec::new())));
            }
            if held == Some(&Type::Int(IntType::U8))
                && let Some(text) = held_text(value.clone(), source)
                && matches!(source, Type::Reference { .. })
            {
                let bytes = SwiftExpression::TypeName(SwiftType::named("Swift", &["Array"]))
                    .call(vec![text.member("bytes")]);
                return Some(self.vector_of(("elements", bytes), target, layouts, span));
            }
        }
        // The text boxed text holds, and where the crate reads where text lies, the box's buffer.
        if *std_type == StdType::String
            && let Type::Std(StdType::Box, boxed) = source
            && boxed.first() == Some(&Type::Str)
        {
            if self.module.places_viewed_text() {
                return Some(Some(
                    Runtime::RustString
                        .value()
                        .member("placedIntoString")
                        .call(vec![value]),
                ));
            }
            return Some(Some(
                self.owned_text(value.member("value"), Some(&Type::Str)),
            ));
        }
        None
    }

    /// The vector of `target` made of `held`, handed by its label: an array of its elements, or the
    /// box whose buffer it takes. It grows by the layout `layouts` hands on.
    fn vector_of(
        &self,
        (label, held): (&str, SwiftExpression),
        target: &Type,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let ty = self.module.swift_type(target, Some(span))?;
        let growth = self.vec_growth(layouts, span)?;
        Some(SwiftExpression::TypeName(ty).call_with(vec![
            Argument {
                label: Some(label.to_owned()),
                value: held,
            },
            Argument {
                label: Some("growth".to_owned()),
                value: growth,
            },
        ]))
    }
}

/// The `str` of `value`, of `source`: a borrow of text, read through a `&mut`, a string's text,
/// or what a boxed `str` holds.
fn held_text(value: SwiftExpression, source: &Type) -> Option<SwiftExpression> {
    match source {
        Type::Reference {
            mutable: false,
            pointee,
        } if **pointee == Type::Str => Some(value),
        Type::Reference {
            mutable: true,
            pointee,
        } if **pointee == Type::Str => Some(value.member("value")),
        Type::Std(StdType::String, _) => Some(value.member("str")),
        Type::Std(StdType::Box, held) if held.first() == Some(&Type::Str) => {
            Some(value.member("value"))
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
        | Type::Projection { .. } => None,
    }
}

/// The elements of `value`, of `source`, a vector or an array of `element`s it gives up.
fn owned_elements(
    value: SwiftExpression,
    source: &Type,
    element: &Type,
) -> Option<SwiftExpression> {
    if let Type::Std(StdType::Vec, held) = source
        && held.first() == Some(element)
    {
        return Some(value.member("elements"));
    }
    if let Type::Array { element: held, .. } = source
        && **held == *element
    {
        return Some(value);
    }
    if let Type::Std(StdType::Box, boxed) = source
        && boxed.first() == Some(&Type::Slice(Ty::new(element.clone())))
    {
        return Some(value.member("value"));
    }
    None
}
