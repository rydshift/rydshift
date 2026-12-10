//! The standard function a standard trait's method is for a type.

use super::super::types::boxed::boxed_mutable_reference;
use crate::index::CrateIndex;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::std_item::collection::{CollectionFunction, CollectionKind};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::num::NumFunction;
use rydshift_ir::std_item::once::OnceFunction;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::path::{PathFunction, PathType};
use rydshift_ir::std_item::proc_macro::{ProcMacroFunction, ProcMacroType, StreamCollection};
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::types::Type;

pub(super) fn from_item(ty: &Type) -> Option<StdItem> {
    CollectionKind::of(ty)
        .map(|kind| StdItem::Collection(CollectionFunction::From(kind)))
        .or(Some(StdItem::Num(NumFunction::From)))
}

pub(super) fn deref_item(ty: &Type, index: &CrateIndex<'_>) -> Option<StdItem> {
    Some(match ty.peel_references() {
        Type::Std(StdType::Rc, _) => StdItem::Cell(CellFunction::RcDeref),
        // A lazy cell dereferences to the value it makes the first time.
        Type::Std(StdType::LazyCell | StdType::LazyLock, _) => {
            StdItem::Once(OnceFunction::LazyForce)
        }
        Type::Std(StdType::Ref | StdType::RwLockReadGuard | StdType::PeekMut, _) => {
            StdItem::Cell(CellFunction::RefDeref)
        }
        Type::Std(StdType::RefMut | StdType::MutexGuard | StdType::RwLockWriteGuard, _) => {
            StdItem::Cell(CellFunction::RefMutDeref)
        }
        // A pinned mutable borrow of a value-like type is the reference object.
        Type::Std(StdType::Pin, pinned)
            if matches!(
                pinned.first(),
                Some(Type::Reference { mutable: true, pointee })
                    if boxed_mutable_reference(pointee, index)
            ) =>
        {
            StdItem::Cell(CellFunction::RefMutDeref)
        }
        // A string, a vector, a box, a buffer of vectored io and what a `Cow` or a pinned value
        // holds share their representation with what they dereference to.
        Type::Std(
            StdType::String
            | StdType::Vec
            | StdType::Box
            | StdType::ManuallyDrop
            | StdType::Pin
            | StdType::IoSlice
            | StdType::IoSliceMut,
            _,
        )
        | Type::Str
        | Type::Slice(_) => StdItem::String(StringFunction::Deref),
        // A buffer of operating-system text or of a path is the bytes it dereferences to.
        Type::Std(StdType::Path(path), _) if path.is_text() => {
            StdItem::String(StringFunction::Deref)
        }
        // A `CString` is the bytes of the `CStr` it dereferences to.
        Type::Std(StdType::CStr(CStrType::CString), _) => StdItem::String(StringFunction::Deref),
        // Nothing else has a standard impl: a type parameter's is the record its bound hands.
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
        | Type::Projection { .. } => return None,
    })
}

pub(super) fn into_iterator_item(ty: &Type) -> Option<StdItem> {
    if ProcMacroType::of(ty) == Some(ProcMacroType::TokenStream) {
        return Some(StdItem::ProcMacro(ProcMacroFunction::TokenStreamIntoIter));
    }
    if let Some(kind) = CollectionKind::of(ty) {
        return Some(StdItem::Collection(CollectionFunction::IntoIter(kind)));
    }
    // An option or a result is iterated as its payload: owned by value, borrowed through a
    // reference.
    let (borrowed, mutable, held) = match ty {
        Type::Reference { mutable, pointee } => (true, *mutable, pointee.as_ref()),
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
        | Type::Projection { .. } => (false, false, ty),
    };
    // A borrowed path is iterated as `iter` steps it.
    if borrowed
        && matches!(
            held,
            Type::Std(StdType::Path(PathType::Path | PathType::PathBuf), _)
        )
    {
        return Some(StdItem::Path(PathFunction::PathIter));
    }
    let is_option = matches!(held, Type::Std(StdType::Option, _));
    let is_result = matches!(held, Type::Std(StdType::Result, _));
    let option_result = match (is_option, is_result, borrowed, mutable) {
        (true, _, false, _) => Some(OptionResultFunction::OptionIntoIter),
        (true, _, true, false) => Some(OptionResultFunction::OptionIter),
        (true, _, true, true) => Some(OptionResultFunction::OptionIterMut),
        (false, true, false, _) => Some(OptionResultFunction::ResultIntoIter),
        (false, true, true, false) => return Some(StdItem::Library(LibraryFunction::ResultIter)),
        (false, true, true, true) => Some(OptionResultFunction::ResultIterMut),
        (false, false, _, _) => None,
    };
    Some(match option_result {
        Some(function) => StdItem::OptionResult(function),
        None => StdItem::Vec(VecFunction::IntoIter),
    })
}

pub(super) fn from_iterator_item(ty: &Type, element: &Type) -> Option<StdItem> {
    if let Some(collection) = StreamCollection::of(ty, element) {
        return Some(StdItem::Iter(collection.function()));
    }
    if let Some(kind) = CollectionKind::of(ty) {
        return Some(StdItem::Collection(CollectionFunction::Collect(kind)));
    }
    let gathered = match ty.peel_references() {
        Type::Std(residual @ (StdType::Option | StdType::Result), parts) => {
            return fallible_collect_item(*residual == StdType::Option, parts.first()?);
        }
        Type::Std(StdType::String, _) => IterFunction::CollectString,
        Type::Std(StdType::Vec, _) => IterFunction::CollectVec,
        // A shared slice gathers the vector it shares.
        Type::Std(StdType::Rc, parts) if matches!(parts.first(), Some(Type::Slice(_))) => {
            IterFunction::CollectVec
        }
        Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str) => {
            IterFunction::CollectString
        }
        Type::Std(StdType::Box, parts) => match parts.first() {
            Some(Type::Str) => IterFunction::CollectString,
            Some(Type::Slice(_)) => IterFunction::CollectVec,
            Some(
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
                | Type::Projection { .. },
            )
            | None => return None,
        },
        Type::Std(StdType::Cow, parts) if matches!(parts.first(), Some(Type::Slice(_))) => {
            IterFunction::CollectVec
        }
        Type::Unit => IterFunction::CollectUnit,
        Type::Never
        | Type::RawPointer { .. }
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
        | Type::Projection { .. } => return None,
    };
    Some(StdItem::Iter(gathered))
}

/// `FromIterator` of `Option<C>` (`option`) or `Result<C, E>`, by what `C` is.
pub(super) fn fallible_collect_item(option: bool, gathered: &Type) -> Option<StdItem> {
    if let Some(kind) = CollectionKind::of(gathered) {
        return Some(StdItem::Collection(if option {
            CollectionFunction::CollectOption(kind)
        } else {
            CollectionFunction::CollectResult(kind)
        }));
    }
    // A boxed, shared or copied-on-write slice gathers the vector it holds, and boxed text and a
    // `Cow` of text the string.
    let elements = matches!(gathered, Type::Std(StdType::Vec, _))
        || matches!(gathered, Type::Std(StdType::Box | StdType::Rc | StdType::Cow, parts) if matches!(parts.first(), Some(Type::Slice(_))));
    let text = matches!(gathered, Type::Std(StdType::String, _))
        || matches!(gathered, Type::Std(StdType::Box | StdType::Cow, parts) if parts.first() == Some(&Type::Str));
    if elements || text {
        return Some(StdItem::Iter(match (elements, option) {
            (true, true) => IterFunction::CollectOptionVec,
            (true, false) => IterFunction::CollectResultVec,
            (false, true) => IterFunction::CollectOptionString,
            (false, false) => IterFunction::CollectResultString,
        }));
    }
    let function = match (gathered.peel_references(), option) {
        (Type::Unit, true) => IterFunction::CollectOptionUnit,
        (Type::Unit, false) => IterFunction::CollectResultUnit,
        (
            Type::Never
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
            | Type::Projection { .. },
            _,
        ) => return None,
    };
    Some(StdItem::Iter(function))
}

pub(super) fn index_item(ty: &Type) -> Option<StdItem> {
    if let Some(kind) = CollectionKind::of(ty) {
        return Some(StdItem::Collection(CollectionFunction::Index(kind)));
    }
    // `OsString`'s only index is `..`, the text it owns, and so is `CString`'s.
    if matches!(
        ty.peel_references(),
        Type::Std(
            StdType::Path(PathType::OsString) | StdType::CStr(CStrType::CString),
            _
        )
    ) {
        return Some(StdItem::String(StringFunction::Deref));
    }
    if matches!(
        ty.peel_references(),
        Type::Str | Type::Std(StdType::String, _)
    ) {
        Some(StdItem::String(StringFunction::Index))
    } else {
        Some(StdItem::Ops(OpsFunction::Index))
    }
}
