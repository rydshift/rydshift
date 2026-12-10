//! `proc_macro`, as a translated program reaches it: never from inside a procedural macro, so
//! never with the compiler's bridge connected. Every value of a type the bridge makes, a span or
//! a token, comes from a constructor that asks the bridge first and panics, so none exists; a
//! call that is handed one is never reached. What is left is what `proc_macro` does without the
//! bridge: `is_available` is false, a `TokenStream` is an empty one, and `Delimiter` and
//! `Spacing` are their variants.

use super::StdType;
use super::iter::IterFunction;
use crate::types::Type;

/// A type of `proc_macro`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum ProcMacroType {
    /// `TokenStream`, which outside a macro is only ever the empty stream `new` makes.
    TokenStream,
    /// `token_stream::IntoIter`, the trees of an empty stream: none.
    TokenStreamIntoIter,
    /// `Delimiter` and `Spacing`, enums whose variants are values.
    Delimiter,
    Spacing,
    /// `ExpandError`, what `expand_expr` of an empty stream gives.
    ExpandError,
    /// The types whose every value the bridge makes, of which none exists.
    Span,
    Group,
    Punct,
    Ident,
    Literal,
    TokenTree,
    LexError,
}

impl ProcMacroType {
    /// The type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "proc_macro::TokenStream" => Self::TokenStream,
            "proc_macro::token_stream::IntoIter" => Self::TokenStreamIntoIter,
            "proc_macro::Delimiter" => Self::Delimiter,
            "proc_macro::Spacing" => Self::Spacing,
            "proc_macro::ExpandError" => Self::ExpandError,
            "proc_macro::Span" => Self::Span,
            "proc_macro::Group" => Self::Group,
            "proc_macro::Punct" => Self::Punct,
            "proc_macro::Ident" => Self::Ident,
            "proc_macro::Literal" => Self::Literal,
            "proc_macro::TokenTree" => Self::TokenTree,
            "proc_macro::LexError" => Self::LexError,
            _ => return None,
        })
    }

    /// The type of `proc_macro` `ty` is, not behind a reference.
    pub fn of(ty: &Type) -> Option<Self> {
        match ty {
            Type::Std(StdType::ProcMacro(held), _) => Some(*held),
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

    /// Whether no value of the type exists: every one is made by the bridge, which a translated
    /// program never has.
    pub const fn is_unmade(self) -> bool {
        match self {
            Self::Span
            | Self::Group
            | Self::Punct
            | Self::Ident
            | Self::Literal
            | Self::TokenTree
            | Self::LexError => true,
            Self::TokenStream
            | Self::TokenStreamIntoIter
            | Self::Delimiter
            | Self::Spacing
            | Self::ExpandError => false,
        }
    }
}

parsed_items! {
    /// A function of `proc_macro` that is handed no value of a type of which none exists.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum ProcMacroFunction {
        IsAvailable = "proc_macro::is_available",
        TokenStreamNew = "proc_macro::TokenStream::new",
        TokenStreamIsEmpty = "proc_macro::TokenStream::is_empty",
        TokenStreamExpandExpr = "proc_macro::TokenStream::expand_expr",
        /// `IntoIterator::into_iter` of a stream, which a back end reaches through the trait.
        TokenStreamIntoIter = "proc_macro::token_stream::IntoIterator::into_iter",
        SpanCallSite = "proc_macro::Span::call_site",
        SpanDefSite = "proc_macro::Span::def_site",
        SpanMixedSite = "proc_macro::Span::mixed_site",
        SpanRecoverProcMacroSpan = "proc_macro::Span::recover_proc_macro_span",
        GroupNew = "proc_macro::Group::new",
        PunctNew = "proc_macro::Punct::new",
        LiteralString = "proc_macro::Literal::string",
        LiteralCharacter = "proc_macro::Literal::character",
        LiteralByteCharacter = "proc_macro::Literal::byte_character",
        LiteralByteString = "proc_macro::Literal::byte_string",
        LiteralCString = "proc_macro::Literal::c_string",
        LiteralF32Unsuffixed = "proc_macro::Literal::f32_unsuffixed",
        LiteralF32Suffixed = "proc_macro::Literal::f32_suffixed",
        LiteralF64Unsuffixed = "proc_macro::Literal::f64_unsuffixed",
        LiteralF64Suffixed = "proc_macro::Literal::f64_suffixed",
        LiteralU8Suffixed = "proc_macro::Literal::u8_suffixed",
        LiteralU16Suffixed = "proc_macro::Literal::u16_suffixed",
        LiteralU32Suffixed = "proc_macro::Literal::u32_suffixed",
        LiteralU64Suffixed = "proc_macro::Literal::u64_suffixed",
        LiteralU128Suffixed = "proc_macro::Literal::u128_suffixed",
        LiteralUsizeSuffixed = "proc_macro::Literal::usize_suffixed",
        LiteralI8Suffixed = "proc_macro::Literal::i8_suffixed",
        LiteralI16Suffixed = "proc_macro::Literal::i16_suffixed",
        LiteralI32Suffixed = "proc_macro::Literal::i32_suffixed",
        LiteralI64Suffixed = "proc_macro::Literal::i64_suffixed",
        LiteralI128Suffixed = "proc_macro::Literal::i128_suffixed",
        LiteralIsizeSuffixed = "proc_macro::Literal::isize_suffixed",
        LiteralU8Unsuffixed = "proc_macro::Literal::u8_unsuffixed",
        LiteralU16Unsuffixed = "proc_macro::Literal::u16_unsuffixed",
        LiteralU32Unsuffixed = "proc_macro::Literal::u32_unsuffixed",
        LiteralU64Unsuffixed = "proc_macro::Literal::u64_unsuffixed",
        LiteralU128Unsuffixed = "proc_macro::Literal::u128_unsuffixed",
        LiteralUsizeUnsuffixed = "proc_macro::Literal::usize_unsuffixed",
        LiteralI8Unsuffixed = "proc_macro::Literal::i8_unsuffixed",
        LiteralI16Unsuffixed = "proc_macro::Literal::i16_unsuffixed",
        LiteralI32Unsuffixed = "proc_macro::Literal::i32_unsuffixed",
        LiteralI64Unsuffixed = "proc_macro::Literal::i64_unsuffixed",
        LiteralI128Unsuffixed = "proc_macro::Literal::i128_unsuffixed",
        LiteralIsizeUnsuffixed = "proc_macro::Literal::isize_unsuffixed",
    }
}

/// What a function of `proc_macro` does without the bridge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProcMacroBehavior {
    /// `is_available`: false.
    Unavailable,
    /// `TokenStream::new`: the empty stream.
    EmptyStream,
    /// `TokenStream::is_empty`: true.
    StreamIsEmpty,
    /// `TokenStream::expand_expr`: `Err(ExpandError)`, as an empty stream has nothing to expand.
    ExpandFails,
    /// `into_iter` of a stream: the iterator of its trees, of which there are none.
    IntoTrees,
    /// A constructor that asks the bridge: it panics as `Bridge::with` does outside a macro.
    Bridge,
    /// `Punct::new`: a character no punctuation is panics first, then the bridge.
    PunctNew,
    /// A float literal: a value that is not finite panics first, then the bridge.
    FloatLiteral(FloatLiteral),
}

/// Which float literal constructor a call is, each of which panics at its own line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloatLiteral {
    F32Unsuffixed,
    F32Suffixed,
    F64Unsuffixed,
    F64Suffixed,
}

impl ProcMacroFunction {
    pub const fn behavior(self) -> ProcMacroBehavior {
        match self {
            Self::IsAvailable => ProcMacroBehavior::Unavailable,
            Self::TokenStreamNew => ProcMacroBehavior::EmptyStream,
            Self::TokenStreamIsEmpty => ProcMacroBehavior::StreamIsEmpty,
            Self::TokenStreamExpandExpr => ProcMacroBehavior::ExpandFails,
            Self::TokenStreamIntoIter => ProcMacroBehavior::IntoTrees,
            Self::PunctNew => ProcMacroBehavior::PunctNew,
            Self::LiteralF32Unsuffixed => {
                ProcMacroBehavior::FloatLiteral(FloatLiteral::F32Unsuffixed)
            }
            Self::LiteralF32Suffixed => ProcMacroBehavior::FloatLiteral(FloatLiteral::F32Suffixed),
            Self::LiteralF64Unsuffixed => {
                ProcMacroBehavior::FloatLiteral(FloatLiteral::F64Unsuffixed)
            }
            Self::LiteralF64Suffixed => ProcMacroBehavior::FloatLiteral(FloatLiteral::F64Suffixed),
            Self::SpanCallSite
            | Self::SpanDefSite
            | Self::SpanMixedSite
            | Self::SpanRecoverProcMacroSpan
            | Self::GroupNew
            | Self::LiteralString
            | Self::LiteralCharacter
            | Self::LiteralByteCharacter
            | Self::LiteralByteString
            | Self::LiteralCString
            | Self::LiteralU8Suffixed
            | Self::LiteralU16Suffixed
            | Self::LiteralU32Suffixed
            | Self::LiteralU64Suffixed
            | Self::LiteralU128Suffixed
            | Self::LiteralUsizeSuffixed
            | Self::LiteralI8Suffixed
            | Self::LiteralI16Suffixed
            | Self::LiteralI32Suffixed
            | Self::LiteralI64Suffixed
            | Self::LiteralI128Suffixed
            | Self::LiteralIsizeSuffixed
            | Self::LiteralU8Unsuffixed
            | Self::LiteralU16Unsuffixed
            | Self::LiteralU32Unsuffixed
            | Self::LiteralU64Unsuffixed
            | Self::LiteralU128Unsuffixed
            | Self::LiteralUsizeUnsuffixed
            | Self::LiteralI8Unsuffixed
            | Self::LiteralI16Unsuffixed
            | Self::LiteralI32Unsuffixed
            | Self::LiteralI64Unsuffixed
            | Self::LiteralI128Unsuffixed
            | Self::LiteralIsizeUnsuffixed => ProcMacroBehavior::Bridge,
        }
    }
}

/// What a stream of `proc_macro` is extended with: trees, streams, or a group, a literal, a
/// punctuation or an identifier, which its impl makes trees of before it takes them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StreamExtension {
    Trees,
    Streams,
    Items,
}

impl StreamExtension {
    /// How `extended` takes `element`, where it is a stream.
    pub fn of(extended: &Type, element: &Type) -> Option<Self> {
        if ProcMacroType::of(extended) != Some(ProcMacroType::TokenStream) {
            return None;
        }
        Some(match ProcMacroType::of(element)? {
            ProcMacroType::TokenTree => Self::Trees,
            ProcMacroType::TokenStream => Self::Streams,
            ProcMacroType::Group
            | ProcMacroType::Literal
            | ProcMacroType::Punct
            | ProcMacroType::Ident => Self::Items,
            ProcMacroType::TokenStreamIntoIter
            | ProcMacroType::Delimiter
            | ProcMacroType::Spacing
            | ProcMacroType::ExpandError
            | ProcMacroType::Span
            | ProcMacroType::LexError => return None,
        })
    }
}

/// What a stream of `proc_macro` is collected of: trees or streams.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StreamCollection {
    Trees,
    Streams,
}

impl StreamCollection {
    /// What `collected` is collected of, where it is a stream of `element`s.
    pub fn of(collected: &Type, element: &Type) -> Option<Self> {
        if ProcMacroType::of(collected) != Some(ProcMacroType::TokenStream) {
            return None;
        }
        match ProcMacroType::of(element)? {
            ProcMacroType::TokenTree => Some(Self::Trees),
            ProcMacroType::TokenStream => Some(Self::Streams),
            ProcMacroType::TokenStreamIntoIter
            | ProcMacroType::Delimiter
            | ProcMacroType::Spacing
            | ProcMacroType::ExpandError
            | ProcMacroType::Span
            | ProcMacroType::Group
            | ProcMacroType::Punct
            | ProcMacroType::Ident
            | ProcMacroType::Literal
            | ProcMacroType::LexError => None,
        }
    }

    /// The iterator's function that collects it.
    pub const fn function(self) -> IterFunction {
        match self {
            Self::Trees => IterFunction::CollectTokenTrees,
            Self::Streams => IterFunction::CollectTokenStreams,
        }
    }
}
