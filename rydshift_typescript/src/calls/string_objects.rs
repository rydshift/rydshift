//! A program that reads a string's capacity holds each `String` as the runtime's `RustString`,
//! which carries it (`StringHolding::Object`); a `&str` is text either way. What reads a
//! string as text reads an object's `text`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::methods::StrMethod;
use super::super::runtime::trait_records::TraitRecordMember;
use crate::decisions::StringHolding;

mod borrowed;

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

    /// How a string is collected, where `function` collects one, by the `FromIterator` of what
    /// its items are: `Some(None)` where they are not text.
    pub(crate) fn string_collect(
        &self,
        function: IterFunction,
        output: &Type,
        impls: &[Proof],
        source_arguments: &[&Expression],
    ) -> Option<Option<StringCollect>> {
        let residual = if function == IterFunction::CollectString {
            ""
        } else if function == IterFunction::CollectOptionString {
            "Option"
        } else if function == IterFunction::CollectResultString {
            "Result"
        } else {
            return None;
        };
        // What is collected is a `String`, or an option or a result of one.
        let collected = if residual.is_empty() {
            Some(output)
        } else if let Type::Std(StdType::Option | StdType::Result, parts) = output {
            parts.first()
        } else {
            None
        };
        // A `String` held as an object grows as the runtime's string object does; any other
        // string, and a box or a cow of text, is collected as text.
        let objects = self.holds_string_objects() && matches!(collected, Some(Type::Std(StdType::String, _)));
        // What `FromIterator` takes, as its impl names it, or else what the iterator yields.
        let named = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::FromIterator))
            .and_then(|proof| proof.trait_ref.arguments.first())
            .cloned();
        let item = named.or_else(|| {
            source_arguments
                .first()
                .and_then(|iterator| yielded(&iterator.ty))
        });
        let held = if residual.is_empty() {
            item
        } else if let Some(Type::Std(StdType::Option | StdType::Result, parts)) = item {
            parts.first().cloned()
        } else {
            None
        };
        let Some(kind) = held.as_ref().and_then(text_item) else {
            return Some(None);
        };
        Some(Some(if objects {
            StringCollect::Object(format!("collect{residual}{}", kind.suffix()))
        } else {
            StringCollect::Text {
                residual: !residual.is_empty(),
                collector: kind.text_collector(),
            }
        }))
    }

    /// `Extend` of a `String`, the receiver a `&mut String`: the text it holds afterwards
    /// written back. A string held as an object grows as Rust's `Extend` of what the items are
    /// grows it; text is the items appended.
    pub(crate) fn string_extended(
        &self,
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (Some(receiver), Some(items), Some(target)) =
            (values.next(), values.next(), arguments.first())
        else {
            return self.rejected(
                span,
                "rydshift: an extension of a string without its operands",
            );
        };
        // An option or a result is iterated for what it holds.
        let items = match arguments.get(1) {
            Some(iterable) => self.other_iterator(items, &iterable.ty),
            None => items,
        };
        let text = self.spill("extended", receiver, &target.ty);
        let current = js.member(js.ident(&text), ReferenceField::Value.as_str());
        let extended = if self.holds_string_objects() {
            let kind = arguments
                .get(1)
                .and_then(|iterator| yielded(&iterator.ty))
                .as_ref()
                .and_then(text_item);
            let Some(kind) = kind else {
                return self.rejected(
                    span,
                    "rydshift: a `String` extended with items that are not text",
                );
            };
            // An array of `&str` handed by value reserves for all of its items at once.
            let str_array = arguments.get(1).is_some_and(|iterable| {
                matches!(
                    &iterable.ty,
                    Type::Array { element, .. }
                        if matches!(element.as_ref(), Type::Reference { pointee, .. } if **pointee == Type::Str)
                )
            });
            let member = if str_array { "extendStrArray" } else { kind.extender() };
            js.call(
                self.runtime_member(RuntimeValue::RustString, member),
                [current, items],
            )
        } else {
            js.call(
                self.runtime_member(RuntimeValue::Str, StrMethod::Extend.as_str()),
                [current, items],
            )
        };
        let assigned = js.target_member(js.ident(&text), ReferenceField::Value.as_str());
        self.push(js.expr_stmt(js.assign(assigned, extended)));
        js.undefined()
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
        let value = if member == StrMethod::IntoBytes {
            value
        } else if matches!(from, Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str))
        {
            // A `Cow<str>` gives the text it owns or borrows.
            self.js
                .call(self.runtime_member(RuntimeValue::Cow, "intoText"), [value])
        } else if matches!(from, Type::Reference { mutable: true, pointee } if **pointee == Type::Str)
            && self.reference_is_boxed(&Type::Str)
        {
            // A `&mut str` a string lends is read for the text it lends.
            self.js.member(value, ReferenceField::Value.as_str())
        } else {
            self.text_of(value, from)
        };
        Ok(self.js.call(
            self.runtime_member(RuntimeValue::RustString, member.as_str()),
            [value],
        ))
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
        let other = trait_ref.arguments.first()?.peel_references();
        let own = trait_ref.self_ty.peel_references();
        let string = |ty: &Type| matches!(ty, Type::Std(StdType::String, _));
        let record = if string(own) && *other == Type::Str {
            StrMethod::PartialEqStr
        } else if *own == Type::Str && string(other) {
            StrMethod::StrPartialEq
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

/// What collecting a `String` takes each item as: `Chars`, `Strs` or `Strings`.
/// How a string is collected: by the runtime's string object's own collector, or as text by the
/// runtime's collector of what its items are, inside an option's or a result's where it is one.
pub(crate) enum StringCollect {
    Object(String),
    Text { residual: bool, collector: &'static str },
}

/// What a string's text items are, each of which `String`'s `Extend` and `FromIterator` grow it by
/// in a way of its own.
#[derive(Clone, Copy)]
enum TextItems {
    Chars,
    /// Text, or a box of it.
    Strs,
    Strings,
    Cows,
}

impl TextItems {
    /// What a string object's collector and extender of them are named after.
    const fn suffix(self) -> &'static str {
        match self {
            TextItems::Chars => "Chars",
            TextItems::Strs => "Strs",
            TextItems::Strings => "Strings",
            TextItems::Cows => "Cows",
        }
    }

    /// The string object's `Extend` of them: a cow's is text's.
    const fn extender(self) -> &'static str {
        match self {
            TextItems::Chars => "extendChars",
            TextItems::Strs | TextItems::Cows => "extendStrs",
            TextItems::Strings => "extendStrings",
        }
    }

    /// The runtime's collector of a string of them as text.
    const fn text_collector(self) -> &'static str {
        match self {
            TextItems::Chars => "collectStringChars",
            TextItems::Strs => "collectString",
            TextItems::Strings => "collectStringStrings",
            TextItems::Cows => "collectStringCows",
        }
    }
}

fn text_item(item: &Type) -> Option<TextItems> {
    match item.peel_references() {
        Type::Char => Some(TextItems::Chars),
        Type::Str => Some(TextItems::Strs),
        Type::Std(StdType::String, _) => Some(TextItems::Strings),
        Type::Std(StdType::Box, parts) if parts.first() == Some(&Type::Str) => Some(TextItems::Strs),
        Type::Std(StdType::Cow, parts)
            if matches!(parts.as_slice(), [Type::Str, Type::Std(StdType::String, _)]) =>
        {
            Some(TextItems::Cows)
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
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

/// What an iterator of type `ty` yields, where its type says: an adapter's item, a range's
/// element, a slice iterator's borrowed element, a char iterator's or a text splitter's, and
/// what an option or a result holds.
fn yielded(ty: &Type) -> Option<Type> {
    if let Some(item) = ty.iterator_item() {
        return Some(item.clone());
    }
    // An array and a vector are iterated by value; a borrow of one, or of a slice, by reference.
    if let Type::Reference { mutable, pointee } = ty
        && let Some(element) = element_held(pointee)
    {
        return Some(Type::Reference {
            mutable: *mutable,
            pointee: Box::new(element.clone()),
        });
    }
    if let Some(element) = element_held(ty) {
        return Some(element.clone());
    }
    // An option and a result are iterated by value for what they hold.
    if let Type::Std(StdType::Option | StdType::Result, parts) = ty {
        return parts.first().cloned();
    }
    let Type::Std(std_type, parts) = ty.peel_references() else {
        return None;
    };
    if matches!(
        std_type,
        StdType::Chars | StdType::CharToLowercase | StdType::CharToUppercase
    ) {
        return Some(Type::Char);
    }
    if matches!(
        std_type,
        StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines
    ) {
        return Some(Type::Str);
    }
    if matches!(
        std_type,
        StdType::Range | StdType::RangeInclusive | StdType::RangeFrom
    ) {
        return parts.first().cloned();
    }
    if matches!(std_type, StdType::SliceIter | StdType::SliceIterMut) {
        return parts.first().map(|element| Type::Reference {
            mutable: *std_type == StdType::SliceIterMut,
            pointee: Box::new(element.clone()),
        });
    }
    None
}

/// The element of an array, a slice or a vector.
fn element_held(ty: &Type) -> Option<&Type> {
    match ty {
        Type::Array { element, .. } | Type::Slice(element) => Some(element),
        Type::Std(StdType::Vec, parts) => parts.first(),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => None,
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
