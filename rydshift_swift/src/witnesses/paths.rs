//! The witnesses of the standard library's impls of operating-system text and paths: the
//! runtime's `OsStrs` and `Paths`, those of what a path is made of, its iterators and errors, and
//! the comparisons of text and paths, each side read as bytes.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types::integer;

/// What one side of a comparison of text is, and the runtime's side that reads it as bytes.
fn side(ty: &Type) -> Option<(bool, Runtime)> {
    match ty.peel_references() {
        Type::Str => Some((false, Runtime::StrSide)),
        Type::Std(StdType::String, _) => Some((false, Runtime::StringSide)),
        Type::Std(StdType::Path(path), _) if path.is_text() => {
            Some((path.is_path(), Runtime::BytesSide))
        }
        Type::Std(StdType::Cow, parts) => match parts.first() {
            Some(Type::Std(StdType::Path(path), _)) if path.is_text() => {
                Some((path.is_path(), Runtime::CowSide))
            }
            Some(_) | None => None,
        },
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Host(_) => None,
    }
}

/// The runtime's namespace of the witnesses of `ty`, a type of `std::path` or operating-system
/// text, or a path's iterator.
fn namespace(ty: &Type) -> Option<Runtime> {
    match ty.peel_references() {
        Type::Std(StdType::Path(path), _) => Some(match path {
            PathType::OsStr | PathType::OsString | PathType::Display => Runtime::OsStrs,
            PathType::Path | PathType::PathBuf => Runtime::Paths,
            PathType::Component => Runtime::PathComponent,
            PathType::Prefix => Runtime::PathPrefix,
            PathType::PrefixComponent => Runtime::PrefixComponent,
            PathType::StripPrefixError => Runtime::StripPrefixError,
            PathType::NormalizeError => Runtime::NormalizeError,
        }),
        Type::Std(StdType::Iterated(StdIterator::PathComponents), _) => {
            Some(Runtime::PathComponents)
        }
        Type::Std(StdType::Iterated(StdIterator::PathIter), _) => Some(Runtime::PathIter),
        Type::Std(StdType::Iterated(StdIterator::PathAncestors), _) => Some(Runtime::PathAncestors),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Host(_) => None,
    }
}

fn text(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::Path(path), _) if path.is_text())
}

/// The name of the runtime's witness of `trait_id` among those every type of text and paths
/// names by the trait: its formats, its copies, its order and hash, and what makes one.
fn named(trait_id: StdTrait) -> Option<&'static str> {
    [
        (StdTrait::Fmt(FmtTrait::Debug), "Debug"),
        (StdTrait::Fmt(FmtTrait::Display), "Display"),
        (StdTrait::Clone, "Clone"),
        (StdTrait::Copy, "Copy"),
        (StdTrait::Ord, "Ord"),
        (StdTrait::Hash, "Hash"),
        (StdTrait::Default, "Default"),
        (StdTrait::FromStr, "FromStr"),
        (StdTrait::FmtWrite, "FmtWrite"),
    ]
    .into_iter()
    .find_map(|(named, name)| (named == trait_id).then_some(name))
}

/// The runtime's `Clone` of the operating-system text or path `ty`, unsized ones included, which
/// a box of one clones what it holds by.
pub(super) fn text_clone_witness(ty: &Type) -> Option<SwiftType> {
    if !text(ty) {
        return None;
    }
    Some(runtime_type(namespace(ty)?, Vec::new()).member("Clone", Vec::new()))
}

impl SwiftCodegen<'_> {
    /// The witness of `proof`, a standard impl, where it is one of text's or a path's; `None`
    /// for any other.
    pub(super) fn path_witness(&self, proof: &Proof, span: SpanId) -> Option<Option<SwiftType>> {
        let own = &proof.trait_ref.self_ty;
        let TraitId::Std(trait_id) = proof.trait_ref.trait_id else {
            return None;
        };
        let member = |runtime: Runtime, name: &str| {
            runtime_type(runtime, Vec::new()).member(name, Vec::new())
        };
        if trait_id == StdTrait::PartialEq || trait_id == StdTrait::PartialOrd {
            let (own_path, own_side) = side(own)?;
            let (other_path, other_side) = side(proof.trait_ref.types().next()?)?;
            let texts = [Runtime::StrSide, Runtime::StringSide];
            if texts.contains(&own_side) && texts.contains(&other_side) {
                return None;
            }
            let runtime = if own_path || other_path {
                Runtime::Paths
            } else {
                Runtime::OsStrs
            };
            let name = if trait_id == StdTrait::PartialEq {
                "PartialEq"
            } else {
                "PartialOrd"
            };
            return Some(Some(runtime_type(runtime, Vec::new()).member(
                name,
                vec![
                    runtime_type(own_side, Vec::new()),
                    runtime_type(other_side, Vec::new()),
                ],
            )));
        }
        if let Some(name) = named(trait_id) {
            return namespace(own).map(|runtime| Some(member(runtime, name)));
        }
        if (trait_id == StdTrait::Index || trait_id == StdTrait::IndexMut)
            && matches!(own, Type::Std(StdType::Path(PathType::OsString), _))
        {
            let name = if trait_id == StdTrait::Index {
                "Index"
            } else {
                "IndexMut"
            };
            return Some(Some(member(Runtime::OsStrs, name)));
        }
        if trait_id == StdTrait::ToOwned && text(own) {
            return Some(Some(member(Runtime::OsStrs, "ToOwned")));
        }
        if trait_id == StdTrait::IntoIterator
            && matches!(own, Type::Reference { pointee, .. }
                if matches!(pointee.as_ref(), Type::Std(StdType::Path(path), _) if path.is_path()))
        {
            return Some(Some(member(Runtime::Paths, "IntoIterator")));
        }
        if (trait_id == StdTrait::Extend || trait_id == StdTrait::FromIterator) && text(own) {
            return Some(self.path_accumulation_witness(proof, trait_id == StdTrait::Extend, span));
        }
        let viewed = trait_id == StdTrait::View(ViewTrait::AsRef)
            || trait_id == StdTrait::View(ViewTrait::Borrow);
        if viewed
            && proof.trait_ref.types().next().is_some_and(text)
            && !matches!(own, Type::Reference { .. })
        {
            return Some(self.path_view_witness(own, span));
        }
        if trait_id == StdTrait::Deref && text(own) {
            return Some(self.path_view_witness(own, span));
        }
        if trait_id == StdTrait::From {
            return self.path_from_witness(proof, span);
        }
        if trait_id == StdTrait::TryFrom
            && *own.peel_references() == Type::Str
            && proof
                .trait_ref
                .types()
                .next()
                .is_some_and(|source| text(source.peel_references()))
        {
            // Text of a view the crate reads where it lies lies where the bytes it views do.
            let witness = if self.places_viewed_text() {
                "PlacedTryIntoStr"
            } else {
                "TryIntoStr"
            };
            return Some(Some(member(Runtime::OsStrs, witness)));
        }
        None
    }

    /// The witness of a `From` that makes text, a path, or a box, a shared pointer or a `Cow` of
    /// either; `None` for any other.
    fn path_from_witness(&self, proof: &Proof, span: SpanId) -> Option<Option<SwiftType>> {
        let target = &proof.trait_ref.self_ty;
        let source = proof.trait_ref.types().next()?;
        let held = source.peel_references();
        let borrowed = matches!(source, Type::Reference { .. });
        let os = |name: &str| runtime_type(Runtime::OsStrs, Vec::new()).member(name, Vec::new());
        let holding = |ty: &Type, holder: StdType| matches!(ty, Type::Std(kind, parts) if *kind == holder && parts.first().is_some_and(text));
        if text(target) {
            if borrowed {
                let viewed = match proof.nested.iter().find(|nested| {
                    nested.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
                }) {
                    Some(view) => self.witness_type(view, span),
                    None => self.path_view_witness(held, span),
                };
                let viewed = match viewed {
                    Some(viewed) => viewed,
                    None => return Some(None),
                };
                let swift_source = match self.swift_type(held, Some(span)) {
                    Some(swift_source) => swift_source,
                    None => return Some(None),
                };
                return Some(Some(
                    runtime_type(Runtime::OsStrs, Vec::new())
                        .member("FromViewed", vec![swift_source, viewed]),
                ));
            }
            return Some(Some(if matches!(held, Type::Std(StdType::String, _)) {
                // The string's buffer, where it lies where the crate reads where.
                os(if self.places_viewed_text() {
                    "PlacedFromString"
                } else {
                    "FromString"
                })
            } else if holding(held, StdType::Box) {
                os("FromBoxed")
            } else if holding(held, StdType::Cow) {
                os("FromCow")
            } else if text(held) {
                runtime_type(
                    Runtime::Reflexive,
                    vec![Runtime::Vec.ty(vec![integer(IntType::U8)])],
                )
            } else {
                return None;
            }));
        }
        if holding(target, StdType::Box) {
            return Some(Some(if holding(held, StdType::Cow) {
                os("BoxedCow")
            } else if borrowed && text(held) {
                os("Boxed")
            } else if text(held) {
                os("IntoBoxed")
            } else {
                return None;
            }));
        }
        if holding(target, StdType::Rc) && text(held) {
            return Some(Some(os("Shared")));
        }
        if holding(target, StdType::Cow) && text(held) {
            return Some(Some(if borrowed {
                os("CowBorrowed")
            } else {
                os("CowOwned")
            }));
        }
        None
    }

    /// The witness that views `held` as the bytes of text or of a path.
    pub(super) fn path_view_witness(&self, held: &Type, span: SpanId) -> Option<SwiftType> {
        let os =
            |name: &str| Some(runtime_type(Runtime::OsStrs, Vec::new()).member(name, Vec::new()));
        if text(held) {
            return Some(runtime_type(
                Runtime::Itself,
                vec![Runtime::Vec.ty(vec![integer(IntType::U8)])],
            ));
        }
        match held {
            Type::Str => os("OfStr"),
            Type::Std(StdType::String, _) => os("OfString"),
            Type::Std(StdType::Path(PathType::Component), _) => {
                Some(runtime_type(Runtime::PathComponent, Vec::new()).member("AsOsStr", Vec::new()))
            }
            Type::Std(StdType::Iterated(StdIterator::PathComponents), _) => {
                Some(runtime_type(Runtime::PathComponents, Vec::new()).member("AsPath", Vec::new()))
            }
            Type::Std(StdType::Iterated(StdIterator::PathIter), _) => {
                Some(runtime_type(Runtime::PathIter, Vec::new()).member("AsPath", Vec::new()))
            }
            Type::Std(StdType::Cow, parts) if parts.first().is_some_and(text) => os("OfCow"),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => {
                self.error(span, "rydshift: a view of text of a type that holds none");
                None
            }
        }
    }

    /// The witness of `Extend` or `FromIterator` of an `OsString` or a `PathBuf`.
    fn path_accumulation_witness(
        &self,
        proof: &Proof,
        extends: bool,
        span: SpanId,
    ) -> Option<SwiftType> {
        let own = &proof.trait_ref.self_ty;
        let item = proof.trait_ref.types().next()?;
        let swift_item = self.swift_type(item, Some(span))?;
        let paths = matches!(own, Type::Std(StdType::Path(path), _) if path.is_path());
        let viewed = || -> Option<SwiftType> {
            match proof.nested.iter().find(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
            }) {
                Some(view) => self.witness_type(view, span),
                None => self.path_view_witness(item.peel_references(), span),
            }
        };
        let glue = || self.drop_glue_type(item, span);
        if paths || extends {
            let runtime = if paths {
                Runtime::Paths
            } else {
                Runtime::OsStrs
            };
            let name = if extends { "Extend" } else { "FromIterator" };
            let mut arguments = vec![swift_item, viewed()?, glue()?];
            // Each of `OsString`'s impls steps its `for` loop at a line of its own.
            if extends && !paths {
                let site = if matches!(item, Type::Std(StdType::Path(PathType::OsString), _)) {
                    "Buffers"
                } else if matches!(item, Type::Std(StdType::Cow, _)) {
                    "Cows"
                } else {
                    "Borrows"
                };
                arguments.push(runtime_type(Runtime::OsStrs, Vec::new()).member(site, Vec::new()));
            }
            return Some(runtime_type(runtime, Vec::new()).member(name, arguments));
        }
        let os = runtime_type(Runtime::OsStrs, Vec::new());
        Some(
            if matches!(item, Type::Std(StdType::Path(PathType::OsString), _)) {
                os.member("FromIteratorOwned", Vec::new())
            } else if matches!(item, Type::Std(StdType::Cow, _)) {
                os.member("FromIteratorCows", Vec::new())
            } else {
                os.member("FromIteratorViewed", vec![swift_item, viewed()?])
            },
        )
    }
}
