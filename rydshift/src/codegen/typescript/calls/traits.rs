//! Runtime records assembled from nested implementation proofs.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::ordering::TraitRecordMember;
use crate::codegen::traits::Codegen;
use crate::ir::call::{Proof, TraitId};
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::StdType;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn nested_std_record(
        &self,
        ty: &Type,
        member: TraitRecordMember,
        nested: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        // A collection is empty by default whatever it holds; any other record is built from
        // the records of its parts.
        if nested.is_empty()
            && !(member == TraitRecordMember::Default
                && matches!(
                    ty.peel_references(),
                    Type::Std(std_type, _) if nested_std_namespace(*std_type).is_some()
                ))
        {
            return None;
        }
        let records: Option<Vec<_>> = nested
            .iter()
            .map(|proof| match proof.trait_ref.trait_id {
                TraitId::Std(StdTrait::Fmt(_)) => self.fmt_record_for_bound(proof, span),
                TraitId::Std(
                    StdTrait::Clone
                    | StdTrait::Copy
                    | StdTrait::PartialEq
                    | StdTrait::Eq
                    | StdTrait::PartialOrd
                    | StdTrait::Ord
                    | StdTrait::Hash
                    | StdTrait::Hasher
                    | StdTrait::Default
                    | StdTrait::StructuralPartialEq
                    | StdTrait::TrivialClone
                    | StdTrait::Iterator
                    | StdTrait::Sized
                    | StdTrait::MetaSized
                    | StdTrait::Binary(_)
                    | StdTrait::Assign(_)
                    | StdTrait::Unary(_)
                    | StdTrait::Deref
                    | StdTrait::DerefMut
                    | StdTrait::Index
                    | StdTrait::IndexMut
                    | StdTrait::From
                    | StdTrait::FromStr
                    | StdTrait::TryFrom
                    | StdTrait::Into
                    | StdTrait::TryInto
                    | StdTrait::IntoIterator
                    | StdTrait::FromIterator
                    | StdTrait::Drop
                    | StdTrait::Future
                    | StdTrait::Fn
                    | StdTrait::FnMut
                    | StdTrait::FnOnce
                    | StdTrait::Error
                    | StdTrait::Destruct,
                )
                | TraitId::User(_) => self.trait_record(proof, span),
            })
            .collect();
        let records = records?;
        match ty.peel_references() {
            Type::Tuple(_) => Some(self.js.call(
                self.runtime_member(RuntimeValue::Tuple, member.as_str()),
                [self.js.array(records)],
            )),
            Type::Array { .. } | Type::Slice(_) | Type::Std(StdType::Vec, _) => {
                let record = records.into_iter().next()?;
                Some(self.js.call(
                    self.runtime_member(RuntimeValue::Vec, member.as_str()),
                    [record],
                ))
            }
            Type::Std(StdType::Box, _) => records.into_iter().next(),
            // The value it holds, whose impls its derived ones are, but for `Debug`.
            Type::Std(StdType::ManuallyDrop, _) if member != TraitRecordMember::Debug => {
                records.into_iter().next()
            }
            Type::Std(std_type, arguments) => {
                let namespace = nested_std_namespace(*std_type)?;
                // A record that takes none of its parts' cannot infer their types.
                let types = if member == TraitRecordMember::Default {
                    arguments
                        .iter()
                        .map(|argument| self.compile_type(argument))
                        .collect()
                } else {
                    Vec::new()
                };
                Some(self.js.call_typed(
                    self.runtime_member(namespace, member.as_str()),
                    types,
                    records,
                ))
            }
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
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _) => None,
        }
    }
}

fn nested_std_namespace(std_type: StdType) -> Option<RuntimeValue> {
    Some(match std_type {
        StdType::Option => RuntimeValue::Option,
        StdType::Result => RuntimeValue::Result,
        StdType::Reverse => RuntimeValue::Reverse,
        StdType::HashMap => RuntimeValue::HashMap,
        StdType::HashSet => RuntimeValue::HashSet,
        StdType::BTreeMap => RuntimeValue::BTreeMap,
        StdType::BTreeSet => RuntimeValue::BTreeSet,
        StdType::VecDeque => RuntimeValue::VecDeque,
        StdType::BinaryHeap => RuntimeValue::BinaryHeap,
        StdType::Range => RuntimeValue::Range,
        StdType::RangeInclusive => RuntimeValue::RangeInclusive,
        StdType::RangeFrom => RuntimeValue::RangeFrom,
        StdType::RangeTo => RuntimeValue::RangeTo,
        StdType::RangeToInclusive => RuntimeValue::RangeToInclusive,
        StdType::Rc => RuntimeValue::Rc,
        StdType::Cell => RuntimeValue::Cell,
        StdType::RefCell => RuntimeValue::RefCell,
        StdType::Ref => RuntimeValue::BorrowRef,
        StdType::RefMut => RuntimeValue::BorrowRefMut,
        StdType::Mutex => RuntimeValue::Mutex,
        StdType::MutexGuard => RuntimeValue::MutexGuard,
        StdType::RwLock => RuntimeValue::RwLock,
        StdType::RwLockReadGuard => RuntimeValue::RwLockReadGuard,
        StdType::RwLockWriteGuard => RuntimeValue::RwLockWriteGuard,
        StdType::ManuallyDrop => RuntimeValue::ManuallyDrop,
        StdType::String
        | StdType::Vec
        | StdType::SliceIter
        | StdType::SliceIterMut
        | StdType::OptionIter
        | StdType::Box
        | StdType::Weak
        | StdType::Duration
        | StdType::PoisonError
        | StdType::TryLockError
        | StdType::Instant
        | StdType::SystemTime
        | StdType::SystemTimeError
        | StdType::MaybeUninit
        | StdType::ExitCode
        | StdType::FmtArguments
        | StdType::FmtArgument
        | StdType::ParseIntError
        | StdType::Utf8Error
        | StdType::FromUtf8Error
        | StdType::TryFromIntError
        | StdType::CharTryFromError
        | StdType::ParseFloatError
        | StdType::Ordering
        | StdType::Alignment
        | StdType::AssertKind
        | StdType::Chars
        | StdType::CharToLowercase
        | StdType::CharToUppercase
        | StdType::RangeFull
        | StdType::PhantomData
        | StdType::Future
        | StdType::Context
        | StdType::Waker
        | StdType::Poll
        | StdType::Pin
        | StdType::VecSplice
        | StdType::Windows
        | StdType::Chunks
        | StdType::CharIndices
        | StdType::Bytes
        | StdType::StrSplit
        | StdType::SplitWhitespace
        | StdType::Lines
        | StdType::FmtError
        | StdType::Formatter
        | StdType::DebugStruct
        | StdType::DebugTuple
        | StdType::DebugList
        | StdType::DebugSet
        | StdType::DebugMap
        | StdType::HashMapIntoIter
        | StdType::HashMapIter
        | StdType::MapValues
        | StdType::MapKeys
        | StdType::HashSetIter
        | StdType::BTreeMapRange
        | StdType::HashEntry
        | StdType::BTreeEntry
        | StdType::Peekable
        | StdType::Iterator => return None,
    })
}
