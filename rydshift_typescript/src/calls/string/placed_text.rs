//! Text the crate reads the address of, as a call on a string or on text gives it: the `Ref` of
//! where it lies (`str/placed.ts`, `str/placed-pieces.ts`), for the text itself, a range of it,
//! what trimming, stripping and splitting leave of it, and each piece a search of it gives.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{CallItem, TraitMethodId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::char::CharFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::slice::generic_index;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::library::library_member_held;
use super::super::super::runtime::methods::StrMethod;
use super::super::text_patterns::pattern_form;
use super::{StrCall, str_call};

/// How the runtime gives the text a call cuts out of text where it lies.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Placing {
    /// A function of its own, handed the text's `Ref` first and then what the plain form is.
    Placed(&'static str),
    /// The plain search, made of the text by a wrapper that places each piece it gives.
    Search(PlacedSearch),
}

/// Which of the runtime's wrappers places the pieces of a search of text.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PlacedSearch {
    /// Each piece, as `Split`, `Lines` and `Matches` give it.
    Pieces,
    /// Each match with where it starts, as `MatchIndices` gives it.
    Indices,
}

impl PlacedSearch {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Pieces => "placedPieces",
            Self::Indices => "placedIndices",
        }
    }
}

/// The library's functions of text that give what they cut out of it, and how each is placed.
const PLACED_LIBRARY: &[(LibraryFunction, Placing)] = &[
    (
        LibraryFunction::StrRsplit,
        Placing::Search(PlacedSearch::Pieces),
    ),
    (
        LibraryFunction::StrRmatches,
        Placing::Search(PlacedSearch::Pieces),
    ),
    (
        LibraryFunction::StrSplitn,
        Placing::Search(PlacedSearch::Pieces),
    ),
    (
        LibraryFunction::StrRsplitn,
        Placing::Search(PlacedSearch::Pieces),
    ),
    (
        LibraryFunction::StrSplitInclusive,
        Placing::Search(PlacedSearch::Pieces),
    ),
    (
        LibraryFunction::StrSplitAsciiWhitespace,
        Placing::Search(PlacedSearch::Pieces),
    ),
    (
        LibraryFunction::StrSplitTerminator,
        Placing::Search(PlacedSearch::Pieces),
    ),
    (
        LibraryFunction::StrRsplitTerminator,
        Placing::Search(PlacedSearch::Pieces),
    ),
    (
        LibraryFunction::StrMatches,
        Placing::Search(PlacedSearch::Pieces),
    ),
    (
        LibraryFunction::StrMatchIndices,
        Placing::Search(PlacedSearch::Indices),
    ),
    (
        LibraryFunction::StrRmatchIndices,
        Placing::Search(PlacedSearch::Indices),
    ),
    (
        LibraryFunction::StrTrimLeft,
        Placing::Placed("placedTrimStart"),
    ),
    (
        LibraryFunction::StrTrimRight,
        Placing::Placed("placedTrimEnd"),
    ),
    (
        LibraryFunction::StrTrimAscii,
        Placing::Placed("placedTrimAscii"),
    ),
    (
        LibraryFunction::StrTrimAsciiStart,
        Placing::Placed("placedTrimAsciiStart"),
    ),
    (
        LibraryFunction::StrTrimAsciiEnd,
        Placing::Placed("placedTrimAsciiEnd"),
    ),
    (
        LibraryFunction::StrStripCircumfix,
        Placing::Placed("placedStripCircumfix"),
    ),
    (
        LibraryFunction::StrTrimPrefix,
        Placing::Placed("placedTrimPrefix"),
    ),
    (
        LibraryFunction::StrTrimSuffix,
        Placing::Placed("placedTrimSuffix"),
    ),
    (
        LibraryFunction::StrRsplitOnce,
        Placing::Placed("placedRsplitOnce"),
    ),
    (
        LibraryFunction::StrSplitAt,
        Placing::Placed("placedSplitAt"),
    ),
    (
        LibraryFunction::StrSplitAtChecked,
        Placing::Placed("placedSplitAtChecked"),
    ),
];

/// How the library's `function` is placed, where it cuts text out of text.
fn placed_library(function: LibraryFunction) -> Option<Placing> {
    PLACED_LIBRARY
        .iter()
        .find(|(listed, _)| *listed == function)
        .map(|(_, placing)| *placing)
}

/// How `function` is placed, where it gives text out of the text it is handed.
fn placed_member(function: StringFunction) -> Option<Placing> {
    Some(match function {
        StringFunction::Deref => Placing::Placed("placedText"),
        StringFunction::Index => Placing::Placed("placedSliceRange"),
        StringFunction::Get => Placing::Placed("placedGetRange"),
        StringFunction::Trim => Placing::Placed("placedTrim"),
        StringFunction::TrimStart => Placing::Placed("placedTrimStart"),
        StringFunction::TrimEnd => Placing::Placed("placedTrimEnd"),
        StringFunction::TrimMatches => Placing::Placed("placedTrimMatches"),
        StringFunction::TrimStartMatches => Placing::Placed("placedTrimStartMatches"),
        StringFunction::TrimEndMatches => Placing::Placed("placedTrimEndMatches"),
        StringFunction::StripPrefix => Placing::Placed("placedStripPrefix"),
        StringFunction::StripSuffix => Placing::Placed("placedStripSuffix"),
        StringFunction::SplitOnce => Placing::Placed("placedSplitOnce"),
        StringFunction::Split | StringFunction::SplitWhitespace | StringFunction::Lines => {
            Placing::Search(PlacedSearch::Pieces)
        }
        StringFunction::New
        | StringFunction::Contains
        | StringFunction::IsEmpty
        | StringFunction::StartsWith
        | StringFunction::Len
        | StringFunction::Capacity
        | StringFunction::Reserve
        | StringFunction::ReserveExact
        | StringFunction::TryReserve
        | StringFunction::TryReserveExact
        | StringFunction::ShrinkToFit
        | StringFunction::ShrinkTo
        | StringFunction::Parse
        | StringFunction::ToUppercase
        | StringFunction::Push
        | StringFunction::Chars
        | StringFunction::PushStr
        | StringFunction::Insert
        | StringFunction::CharIndices
        | StringFunction::Bytes
        | StringFunction::GetMut
        | StringFunction::Find
        | StringFunction::Rfind
        | StringFunction::Replace
        | StringFunction::ToLowercase
        | StringFunction::EndsWith
        | StringFunction::Repeat
        | StringFunction::AsBytes
        | StringFunction::ToAsciiUppercase
        | StringFunction::ToAsciiLowercase
        | StringFunction::MakeAsciiUppercase
        | StringFunction::MakeAsciiLowercase
        | StringFunction::EqIgnoreAsciiCase
        | StringFunction::Truncate
        | StringFunction::Clear
        | StringFunction::InsertStr
        | StringFunction::Retain
        | StringFunction::Remove
        | StringFunction::Pop
        | StringFunction::SplitOff
        | StringFunction::Drain
        | StringFunction::ReplaceRange => return None,
    })
}

/// Whether `output` is text, or text an option holds, alone or as the two halves of a split.
fn gives_text(output: &Type) -> bool {
    let text = |ty: &Type| matches!(ty, Type::Reference { mutable: false, pointee } if **pointee == Type::Str);
    let halves = |ty: &Type| matches!(ty, Type::Tuple(halves) if halves.len() == 2 && halves.iter().all(text));
    match output {
        Type::Std(StdType::Option, held) => {
            held.first().is_some_and(|held| halves(held) || text(held))
        }
        output => halves(output) || text(output),
    }
}

/// Whether `output` is a search of text, which gives the pieces it cuts out of it.
fn gives_pieces(output: &Type) -> bool {
    matches!(
        output,
        Type::Std(
            StdType::StrSplit
                | StdType::SplitWhitespace
                | StdType::Lines
                | StdType::Iterated(StdIterator::StrPieces),
            _
        )
    )
}

/// Whether `ty` is or holds a search of text whose type does not name the text it gives, which
/// a crate that reads the addresses of text holds placing each piece where it lies.
pub(crate) fn holds_text_pieces(ty: &Type) -> bool {
    match ty {
        Type::Std(
            StdType::StrSplit
            | StdType::SplitWhitespace
            | StdType::Lines
            | StdType::Iterated(StdIterator::StrPieces),
            _,
        ) => true,
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            holds_text_pieces(pointee)
        }
        Type::Slice(element) | Type::Array { element, .. } => holds_text_pieces(element),
        Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
            parts.iter().any(holds_text_pieces)
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Int(_)
        | Type::Float(_)
        | Type::Str
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => false,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether the crate reads the addresses of text, so a search of it gives each piece where it
    /// lies, as its `Ref`.
    pub(crate) fn places_pieces(&self) -> bool {
        self.addressed_pointee(&Type::Str)
    }

    /// The `&mut str` a `String` held as an object, `string`, lends: where its buffer lies, where
    /// the crate reads the address of text.
    pub(crate) fn lent_str(&self, string: JsExpression<'a>) -> JsExpression<'a> {
        let member = if self.places_pieces() {
            StrMethod::PlacedLentStr
        } else {
            StrMethod::LentStr
        };
        self.js.call(
            self.runtime_member(RuntimeValue::RustString, member.as_str()),
            [string],
        )
    }

    /// How the call of `item` gives text the crate reads the address of, of a string or of text,
    /// at a range that is no type generic code is handed: where it lies.
    fn placing(&self, item: StdItem, arguments: &[&Expression], output: &Type) -> Option<Placing> {
        // `encode_utf8` gives the text it writes, where the bytes it writes lie.
        if item == StdItem::Char(CharFunction::EncodeUtf8) {
            return self
                .places_pieces()
                .then_some(Placing::Placed("placedEncodeUtf8"));
        }
        // Text made of bytes lies where they do, and what characters have left where it lies.
        if let Some(member) = self.placed_made_text(item, arguments, output) {
            return Some(Placing::Placed(member));
        }
        let receiver = arguments.first()?;
        // `as_deref` of an optional string gives its text, where the string's buffer lies.
        if item == StdItem::OptionResult(OptionResultFunction::OptionAsDeref) {
            let optional_string = matches!(
                receiver.ty.peel_references(),
                Type::Std(StdType::Option, held)
                    if matches!(held.first(), Some(Type::Std(StdType::String, _)))
            );
            return (optional_string && gives_text(output) && self.places_pieces())
                .then_some(Placing::Placed("placedText"));
        }
        let placing = if let StdItem::String(function) = item {
            placed_member(function)?
        } else if let StdItem::Library(function) = item {
            placed_library(function)?
        } else {
            return None;
        };
        let of_text = matches!(
            receiver.ty.peel_references(),
            Type::Str | Type::Std(StdType::String, _)
        );
        let generic = arguments
            .get(1)
            .is_some_and(|index| generic_index(&index.ty));
        let gives = match placing {
            Placing::Placed(_) => gives_text(output),
            Placing::Search(_) => gives_pieces(output),
        };
        (of_text && !generic && gives && self.places_pieces()).then_some(placing)
    }

    /// Whether the call of `item` gives the text it is handed where it lies, as its `Ref`.
    pub(crate) fn places_text(
        &self,
        item: &CallItem,
        arguments: &[Expression],
        output: &Type,
    ) -> bool {
        let item = match item {
            CallItem::Std(item) => *item,
            CallItem::TraitMethod {
                method: TraitMethodId::Std(method),
                ..
            } => {
                if method.method == StdTraitMethodName::Deref {
                    StdItem::String(StringFunction::Deref)
                } else if method.method == StdTraitMethodName::Index {
                    StdItem::String(StringFunction::Index)
                } else {
                    return false;
                }
            }
            CallItem::Function(_) | CallItem::TraitMethod { .. } | CallItem::Host(_) => {
                return false;
            }
        };
        let arguments: Vec<&Expression> = arguments.iter().collect();
        self.gives_viewed_text(item, &arguments) || self.placing(item, &arguments, output).is_some()
    }

    /// Whether the receiver of the standard call of `item` is handed as the `Ref` of the text it
    /// is, which the call gives where it lies.
    pub(crate) fn hands_placed_text(
        &self,
        item: StdItem,
        arguments: &[&Expression],
        output: &Type,
    ) -> bool {
        self.placing(item, arguments, output).is_some()
    }

    /// The call of `function`, on `values`, as its placed form where it has one: its receiver
    /// the `Ref` of text, or a string, and the rest as the plain form takes them.
    pub(super) fn placed_text_call(
        &self,
        function: StringFunction,
        arguments: &[&Expression],
        output: &Type,
        values: &mut std::vec::IntoIter<JsExpression<'a>>,
    ) -> Option<JsExpression<'a>> {
        let placing = self.placing(StdItem::String(function), arguments, output)?;
        let receiver = values.next()?;
        let rest = arguments.get(1..).unwrap_or_default();
        let handed: Vec<JsExpression<'a>> = values.collect();
        let mut operands = if matches!(function, StringFunction::Index | StringFunction::Get) {
            self.indexed_operands(handed, rest)
        } else {
            self.texts(handed.into_iter(), rest)
        };
        let member = match placing {
            Placing::Placed(member) => member,
            Placing::Search(search) => {
                let StrCall::Value(plain) = str_call(function) else {
                    return None;
                };
                // A split by a pattern is handed which of Rust's patterns it is.
                if plain == StrMethod::Split {
                    operands.push(self.js.string(pattern_form(&rest.last()?.ty)?));
                }
                operands.insert(0, self.runtime_member(RuntimeValue::Str, plain.as_str()));
                search.as_str()
            }
        };
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Str, member),
            std::iter::once(receiver).chain(operands),
        ))
    }

    /// The call of the library's `function` as its placed form, where it has one: of `operands`
    /// as the plain form takes them, the first the `Ref` of text, or a string.
    pub(crate) fn placed_library_call(
        &self,
        function: LibraryFunction,
        arguments: &[&Expression],
        output: &Type,
        mut operands: Vec<JsExpression<'a>>,
    ) -> Option<JsExpression<'a>> {
        let placing = self.placing(StdItem::Library(function), arguments, output)?;
        let receiver = (!operands.is_empty()).then(|| operands.remove(0))?;
        let member = match placing {
            Placing::Placed(member) => member,
            Placing::Search(search) => {
                let (namespace, plain) = library_member_held(function, self.program.integers);
                operands.insert(0, self.runtime_member(namespace, plain));
                search.as_str()
            }
        };
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Str, member),
            std::iter::once(receiver).chain(operands),
        ))
    }
}
