//! The standard library's trait methods a call names, parsed from their paths.

use super::std_methods::{RangeBoundsMethod, StdTraitMethod, StdTraitMethodName, WakeMethod};
use crate::std_item::StdTrait;
use crate::std_item::descriptors::DescriptorTrait;
use crate::std_item::fmt::{FmtTrait, Written};
use crate::std_item::hasher::HasherMethod;
use crate::std_item::io::{BufReadMethod, IoReadMethod, IoWriteMethod, SeekMethod};
use crate::std_item::traits::ViewTrait;

impl StdTraitMethod {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::convert::From::from" => Self {
                trait_id: StdTrait::From,
                method: StdTraitMethodName::From,
            },
            "core::convert::Into::into" => Self {
                trait_id: StdTrait::Into,
                method: StdTraitMethodName::Into,
            },
            "core::convert::TryFrom::try_from" => Self {
                trait_id: StdTrait::TryFrom,
                method: StdTraitMethodName::TryFrom,
            },
            "core::convert::TryInto::try_into" => Self {
                trait_id: StdTrait::TryInto,
                method: StdTraitMethodName::TryInto,
            },
            "core::ops::deref::Deref::deref" => Self {
                trait_id: StdTrait::Deref,
                method: StdTraitMethodName::Deref,
            },
            "core::ops::deref::DerefMut::deref_mut" => Self {
                trait_id: StdTrait::DerefMut,
                method: StdTraitMethodName::DerefMut,
            },
            "core::iter::traits::collect::IntoIterator::into_iter" => Self {
                trait_id: StdTrait::IntoIterator,
                method: StdTraitMethodName::IntoIterator,
            },
            "core::iter::traits::accum::Sum::sum" => Self {
                trait_id: StdTrait::Sum,
                method: StdTraitMethodName::Sum,
            },
            "core::iter::traits::accum::Product::product" => Self {
                trait_id: StdTrait::Product,
                method: StdTraitMethodName::Product,
            },
            "core::iter::traits::collect::FromIterator::from_iter"
            | "core::iter::traits::iterator::Iterator::collect" => Self {
                trait_id: StdTrait::FromIterator,
                method: StdTraitMethodName::FromIterator,
            },
            "core::ops::index::Index::index" => Self {
                trait_id: StdTrait::Index,
                method: StdTraitMethodName::Index,
            },
            "core::ops::index::IndexMut::index_mut" => Self {
                trait_id: StdTrait::IndexMut,
                method: StdTraitMethodName::IndexMut,
            },
            "core::str::traits::FromStr::from_str" => Self {
                trait_id: StdTrait::FromStr,
                method: StdTraitMethodName::FromStr,
            },
            "core::hash::Hash::hash" => Self {
                trait_id: StdTrait::Hash,
                method: StdTraitMethodName::Hash,
            },
            "core::fmt::Display::fmt" => Self {
                trait_id: StdTrait::Fmt(FmtTrait::Display),
                method: StdTraitMethodName::Format(FmtTrait::Display),
            },
            "alloc::task::Wake::wake" => Self {
                trait_id: StdTrait::Wake,
                method: StdTraitMethodName::Wake(WakeMethod::Wake),
            },
            "alloc::task::Wake::wake_by_ref" => Self {
                trait_id: StdTrait::Wake,
                method: StdTraitMethodName::Wake(WakeMethod::WakeByRef),
            },
            "alloc::task::LocalWake::wake" => Self {
                trait_id: StdTrait::LocalWake,
                method: StdTraitMethodName::Wake(WakeMethod::Wake),
            },
            "alloc::task::LocalWake::wake_by_ref" => Self {
                trait_id: StdTrait::LocalWake,
                method: StdTraitMethodName::Wake(WakeMethod::WakeByRef),
            },
            "std::process::Termination::report" => Self {
                trait_id: StdTrait::Termination,
                method: StdTraitMethodName::Report,
            },
            "core::error::Error::source" => Self {
                trait_id: StdTrait::Error,
                method: StdTraitMethodName::Source,
            },
            "core::error::Error::description" => Self {
                trait_id: StdTrait::Error,
                method: StdTraitMethodName::Description,
            },
            "core::error::Error::cause" => Self {
                trait_id: StdTrait::Error,
                method: StdTraitMethodName::Cause,
            },
            "core::any::Any::type_id" => Self {
                trait_id: StdTrait::Any,
                method: StdTraitMethodName::TypeId,
            },
            "alloc::string::ToString::to_string" => Self {
                trait_id: StdTrait::ToString,
                method: StdTraitMethodName::ToString,
            },
            "alloc::borrow::ToOwned::to_owned" => Self {
                trait_id: StdTrait::ToOwned,
                method: StdTraitMethodName::ToOwned,
            },
            "alloc::borrow::ToOwned::clone_into" => Self {
                trait_id: StdTrait::ToOwned,
                method: StdTraitMethodName::CloneInto,
            },
            "core::fmt::Debug::fmt" => Self {
                trait_id: StdTrait::Fmt(FmtTrait::Debug),
                method: StdTraitMethodName::Format(FmtTrait::Debug),
            },
            "core::hash::BuildHasher::build_hasher" => Self {
                trait_id: StdTrait::BuildHasher,
                method: StdTraitMethodName::BuildHasher,
            },
            "core::hash::BuildHasher::hash_one" => Self {
                trait_id: StdTrait::BuildHasher,
                method: StdTraitMethodName::HashOne,
            },
            _ if let Some(format) = formatting_method(path) => Self {
                trait_id: StdTrait::Fmt(format),
                method: StdTraitMethodName::Format(format),
            },
            "core::fmt::Write::write_fmt" => Self {
                trait_id: StdTrait::FmtWrite,
                method: StdTraitMethodName::Write(Written::Arguments),
            },
            "core::fmt::Write::write_str" => Self {
                trait_id: StdTrait::FmtWrite,
                method: StdTraitMethodName::Write(Written::Text),
            },
            "core::fmt::Write::write_char" => Self {
                trait_id: StdTrait::FmtWrite,
                method: StdTraitMethodName::Write(Written::Char),
            },
            _ if let Some(method) = path
                .strip_prefix("core::ops::range::RangeBounds::")
                .and_then(RangeBoundsMethod::parse) =>
            {
                Self {
                    trait_id: StdTrait::RangeBounds,
                    method: StdTraitMethodName::RangeBounds(method),
                }
            }
            _ if let Some(method) = IoWriteMethod::parse(path) => Self {
                trait_id: StdTrait::IoWrite,
                method: StdTraitMethodName::IoWrite(method),
            },
            _ if let Some(method) = IoReadMethod::parse(path) => Self {
                trait_id: StdTrait::IoRead,
                method: StdTraitMethodName::IoRead(method),
            },
            _ if let Some(method) = BufReadMethod::parse(path) => Self {
                trait_id: StdTrait::BufRead,
                method: StdTraitMethodName::BufRead(method),
            },
            _ if let Some(method) = SeekMethod::parse(path) => Self {
                trait_id: StdTrait::Seek,
                method: StdTraitMethodName::Seek(method),
            },
            _ if let Some(method) = HasherMethod::of_path(path) => Self {
                trait_id: StdTrait::Hasher,
                method: StdTraitMethodName::Hasher(method),
            },
            _ if let Some(descriptor) = DescriptorTrait::of_method(path) => Self {
                trait_id: StdTrait::Descriptor(descriptor),
                method: StdTraitMethodName::Descriptor(descriptor),
            },
            _ => {
                let view = ViewTrait::of_method(path)?;
                Self {
                    trait_id: StdTrait::View(view),
                    method: StdTraitMethodName::View(view),
                }
            }
        })
    }
}

/// The formatting trait whose `fmt` is at `path`, of the traits but `Display` and `Debug`.
fn formatting_method(path: &str) -> Option<FmtTrait> {
    Some(
        match path.strip_prefix("core::fmt::")?.strip_suffix("::fmt")? {
            "Octal" => FmtTrait::Octal,
            "LowerHex" => FmtTrait::LowerHex,
            "UpperHex" => FmtTrait::UpperHex,
            "Binary" => FmtTrait::Binary,
            "LowerExp" => FmtTrait::LowerExp,
            "UpperExp" => FmtTrait::UpperExp,
            "Pointer" => FmtTrait::Pointer,
            _ => return None,
        },
    )
}
