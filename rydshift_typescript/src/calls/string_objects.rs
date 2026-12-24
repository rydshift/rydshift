//! A program that reads a string's capacity holds each `String` as the runtime's `RustString`,
//! which carries it (`StringHolding::Object`); a `&str` is text either way. What reads a
//! string as text reads an object's `text`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::methods::StrMethod;
use super::super::runtime::trait_records::TraitRecordMember;
use crate::decisions::StringHolding;

mod borrowed;
pub(crate) mod items;

/// The member of a `RustString` that holds its text.
pub(crate) const STRING_TEXT: &str = "text";

impl<'a> TsCodegen<'_, 'a> {
    /// Whether the program holds a `String` as an object.
    pub(crate) fn holds_string_objects(&self) -> bool {
        self.program.string_holding == StringHolding::Object
    }

    /// The runtime's mark of how the program holds the text a read makes.
    pub(crate) fn text_holding(&self) -> JsExpression<'a> {
        let holding = if self.holds_string_objects() {
            "TEXT_OBJECTS"
        } else {
            "PLAIN_TEXT"
        };
        self.runtime_member(RuntimeValue::Io, holding)
    }

    /// Whether a value of `ty` is a string the program holds as an object: a `String`, or a
    /// shared reference to one, which is the string itself.
    pub(crate) fn string_object(&self, ty: &Type) -> bool {
        self.holds_string_objects() && shared_string(ty)
    }

    /// `value`, of type `ty`, as text: an object's text, and anything else as it is.
    pub(crate) fn text_of(&self, value: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
        if self.string_object(ty) {
            self.js.member(value, STRING_TEXT)
        } else {
            value
        }
    }

    /// `From::from` that makes a `String` held as an object, or a byte vector of one, which
    /// keeps its buffer. A `String` from a `String` (or a `Cow<str>`) is that string; from any
    /// other text it has room for exactly that text.
    pub(crate) fn object_string_converted(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        if !self.holds_string_objects() {
            return Err(value);
        }
        let source = from.peel_references();
        let owned_string = matches!(from, Type::Std(StdType::String, _));
        let target = to.peel_references();
        let member = if let Type::Std(StdType::String, _) = target {
            if owned_string {
                return Ok(value);
            }
            if *source == Type::Char {
                StrMethod::FromChar
            } else {
                StrMethod::From
            }
        } else if matches!(target, Type::Std(StdType::Vec, _)) && owned_string {
            StrMethod::IntoBytes
        } else {
            return Err(value);
        };
        // A `Cow<str>` gives up the string it owns, or a string of the text it borrows.
        if matches!(from, Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str)) {
            return Ok(self.js.call(
                self.runtime_member(RuntimeValue::Cow, "intoString"),
                [value],
            ));
        }
        let value = if member == StrMethod::IntoBytes {
            value
        } else if matches!(from, Type::Reference { mutable: true, pointee } if **pointee == Type::Str)
            && self.reference_is_boxed(&Type::Str)
        {
            // A `&mut str` a string lends is read for the text it lends.
            self.js.member(value, ReferenceField::Value.as_str())
        } else {
            self.text_of(value, from)
        };
        // A vector of a string's buffer lies where the buffer did, where the crate reads where.
        let name = match self.kept_string_bytes() {
            Some(kept) if member == StrMethod::IntoBytes => kept,
            Some(_) | None => member.as_str(),
        };
        Ok(self
            .js
            .call(self.runtime_member(RuntimeValue::RustString, name), [value]))
    }

    /// Whether a conversion from `source` to `target` reads a `String` held as an object as
    /// text: one that makes anything but a `String`, a byte vector of it, or what holds the
    /// `String` itself, such as an `Rc<String>`.
    pub(crate) fn reads_string_object(&self, source: &Type, target: &Type) -> bool {
        let holds_string = matches!(
            target,
            Type::Std(_, parts) if matches!(parts.first(), Some(Type::Std(StdType::String, _)))
        );
        self.holds_string_objects()
            && matches!(source, Type::Std(StdType::String, _))
            && !matches!(target, Type::Std(StdType::String | StdType::Vec, _))
            && !holds_string
    }

    /// What a library function of text is in a program that holds a `String` as an object.
    pub(crate) fn object_string_library(
        &self,
        function: LibraryFunction,
        namespace: RuntimeValue,
    ) -> ObjectStringLibrary {
        if !self.holds_string_objects() || namespace != RuntimeValue::Str {
            return ObjectStringLibrary::Unchanged;
        }
        if matches!(
            function,
            LibraryFunction::StringWithCapacity
                | LibraryFunction::StringFromUtf8
                | LibraryFunction::StringFromUtf8Unchecked
                | LibraryFunction::StringFromUtf8Lossy
                | LibraryFunction::StringIntoBytes
                | LibraryFunction::StrIntoString
                | LibraryFunction::StrReplacen
        ) {
            ObjectStringLibrary::Makes
        } else {
            ObjectStringLibrary::Unchanged
        }
    }

    /// The record of `String == str` or `str == String` where a `String` is held as an object,
    /// which compares its text.
    pub(crate) fn mixed_text_equality(
        &self,
        member: TraitRecordMember,
        trait_ref: &TraitRef,
    ) -> Option<JsExpression<'a>> {
        if !self.holds_string_objects() || member != TraitRecordMember::PartialEq {
            return None;
        }
        let other = trait_ref.types().next()?.peel_references();
        let own = trait_ref.self_ty.peel_references();
        let string = |ty: &Type| matches!(ty, Type::Std(StdType::String, _));
        let placed = self.places_pieces();
        let record = if string(own) && *other == Type::Str {
            if placed {
                StrMethod::PartialEqPlacedStr
            } else {
                StrMethod::PartialEqStr
            }
        } else if *own == Type::Str && string(other) {
            if placed {
                StrMethod::PlacedStrPartialEq
            } else {
                StrMethod::StrPartialEq
            }
        } else {
            return None;
        };
        Some(self.runtime_member(RuntimeValue::RustString, record.as_str()))
    }

    /// The namespace of a function that makes or changes a `String`.
    pub(crate) fn string_namespace(&self) -> RuntimeValue {
        match self.program.string_holding {
            StringHolding::Text => RuntimeValue::Str,
            StringHolding::Object => RuntimeValue::RustString,
        }
    }
}

/// A library function of text where a `String` is held as an object.
pub(crate) enum ObjectStringLibrary {
    /// It reads text, which an object's argument is read as.
    Unchanged,
    /// It makes or takes a `String`: the `RustString` function of its name.
    Makes,
}

/// Whether `ty` is a `String`, or a shared reference to one.
fn shared_string(ty: &Type) -> bool {
    match ty {
        Type::Std(StdType::String, _) => true,
        Type::Reference {
            mutable: false,
            pointee,
        } => shared_string(pointee),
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
        | Type::Projection { .. } => false,
    }
}

/// Whether `to_string` of a `self_ty` may be one the standard library specializes, which the
/// `Display` record of the type it is says.
#[derive(Clone, Copy)]
pub(crate) enum Specialization {
    /// The record's `specToString`, where it has one: a type of its own, a type parameter, or
    /// text however borrowed.
    Possible,
    /// Written through `Display`: a reference to anything but text, and a `NonZero`, a
    /// `Wrapping` or a `Saturating`, whose records are their integer's.
    None,
}

pub(crate) fn specializes_to_string(self_ty: &Type) -> Specialization {
    match self_ty {
        Type::Std(StdType::NonZero | StdType::Wrapping | StdType::Saturating, _) => {
            Specialization::None
        }
        Type::Reference { pointee, .. } => match pointee.as_ref() {
            Type::Str => Specialization::Possible,
            Type::Reference { .. } => specializes_to_string(pointee),
            Type::Unit
            | Type::RawPointer { .. }
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => Specialization::None,
        },
        Type::Unit
        | Type::RawPointer { .. }
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => Specialization::Possible,
    }
}
