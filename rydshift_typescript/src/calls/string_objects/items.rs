//! A `String`'s `Extend` and `FromIterator` by what its items are: characters, text, boxed text,
//! strings and cows of text, each of which Rust's grows the string by in a way of its own.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::iterator::IterMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// The call that collects `receiver` into a `String` as `collected` says: by the string
    /// object's own collector, by `method`, the shunt of an option's or a result's, into what the
    /// payloads' own `FromIterator` collects, or by the collector of what the items are.
    pub(crate) fn string_collected(
        &self,
        collected: Option<StringCollect>,
        method: IterMethod,
        receiver: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        match collected {
            Some(StringCollect::Object(member)) => self.js.call(
                self.runtime_member(RuntimeValue::RustString, &member),
                [receiver],
            ),
            Some(StringCollect::Text {
                residual: true,
                collector,
            }) => self.js.call(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                [receiver, self.runtime_member(RuntimeValue::Iter, collector)],
            ),
            Some(StringCollect::Text {
                residual: false,
                collector,
            }) => self.js.call(
                self.runtime_member(RuntimeValue::Iter, collector),
                [receiver],
            ),
            None => self.rejected(
                span,
                "rydshift: a `String` collected from items that are not text",
            ),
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
        let objects =
            self.holds_string_objects() && matches!(collected, Some(Type::Std(StdType::String, _)));
        // What `FromIterator` takes, as its impl names it, or else what the iterator yields.
        let named = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::FromIterator))
            .and_then(|proof| proof.trait_ref.types().next())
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
        // The extension writes the string's place as it grows, as a panic leaves what it pushed.
        let text = self.spill("extended", receiver, &target.ty);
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
        let str_array = self.holds_string_objects()
            && arguments.get(1).is_some_and(|iterable| {
                matches!(
                    &iterable.ty,
                    Type::Array { element, .. }
                        if matches!(element.as_ref(), Type::Reference { pointee, .. } if **pointee == Type::Str)
                )
            });
        let member = if str_array {
            "extendStrArray"
        } else {
            kind.extender()
        };
        js.call(
            self.runtime_member(self.string_namespace(), member),
            [js.ident(&text), items],
        )
    }
}

/// How a string is collected: by the runtime's string object's own collector, or as text by the
/// runtime's collector of what its items are, inside an option's or a result's where it is one.
pub(crate) enum StringCollect {
    Object(String),
    Text {
        residual: bool,
        collector: &'static str,
    },
}

/// What a string's text items are, each of which `String`'s `Extend` and `FromIterator` grow it by
/// in a way of its own.
#[derive(Clone, Copy)]
enum TextItems {
    Chars,
    Strs,
    Boxes,
    Strings,
    Cows,
}

impl TextItems {
    /// What a string object's collector and extender of them are named after.
    const fn suffix(self) -> &'static str {
        match self {
            TextItems::Chars => "Chars",
            TextItems::Strs => "Strs",
            TextItems::Boxes => "Boxes",
            TextItems::Strings => "Strings",
            TextItems::Cows => "Cows",
        }
    }

    /// The string's `Extend` of them, of the object or of the text: each its own impl's.
    const fn extender(self) -> &'static str {
        match self {
            TextItems::Chars => "extendChars",
            TextItems::Strs => "extendStrs",
            TextItems::Boxes => "extendBoxes",
            TextItems::Strings => "extendStrings",
            TextItems::Cows => "extendCows",
        }
    }

    /// The runtime's collector of a string of them as text.
    const fn text_collector(self) -> &'static str {
        match self {
            TextItems::Chars => "collectStringChars",
            TextItems::Strs => "collectString",
            TextItems::Boxes => "collectStringBoxes",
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
        Type::Std(StdType::Box, parts) if parts.first() == Some(&Type::Str) => {
            Some(TextItems::Boxes)
        }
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
            pointee: Ty::new(element.clone()),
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
            pointee: Ty::new(element.clone()),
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
        | Type::RawPointer { .. }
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
