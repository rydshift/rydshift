//! Runtime records assembled from nested implementation proofs.

mod clones;
mod namespaces;

use self::clones::held_clone;
use self::namespaces::nested_std_namespace;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{EqCapability, Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::{Owner, StdIterator};
use rydshift_ir::std_sites::{CollectionsSite, SlicesSite};
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::records::RefRecordMethod;
use super::super::runtime::trait_records::TraitRecordMember;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn nested_std_record(
        &self,
        bound: &Proof,
        member: TraitRecordMember,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let ty = &bound.trait_ref.self_ty;
        let nested = bound.nested.as_ref();
        if member == TraitRecordMember::BuildHasher
            && matches!(
                ty.peel_references(),
                Type::Std(StdType::BuildHasherDefault, _)
            )
        {
            return self.build_hasher_default_record(bound, span);
        }
        if member == TraitRecordMember::Default && default_iterator(ty) {
            return Some(self.js.call_typed(
                self.runtime_member(RuntimeValue::Iter, member.as_str()),
                vec![self.iterated(ty)?],
                [],
            ));
        }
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
        // `Rc`'s `==` of what is `Eq` compares by identity first: the proof that it is says so.
        let identity = member == TraitRecordMember::PartialEq
            && matches!(ty.peel_references(), Type::Std(StdType::Rc, _))
            && bound.eq == EqCapability::Yes;
        let adaptive = member == TraitRecordMember::PartialEq
            && matches!(ty.peel_references(), Type::Std(StdType::Rc, _))
            && bound.eq == EqCapability::Handed;
        let member = match (identity, adaptive) {
            (true, false) => TraitRecordMember::PartialEqIdentity,
            (false, true) => TraitRecordMember::PartialEqAdaptive,
            (false, false) => member,
            (true, true) => member,
        };
        // A heap's guard is written by its element's `Debug` alone, though its impl bounds `Ord`,
        // and a buffered writer by its writer's, though its impl bounds `Write`.
        let guard = matches!(
            ty.peel_references(),
            Type::Std(
                StdType::PeekMut | StdType::BufWriter | StdType::LineWriter,
                _
            )
        );
        // `Cell`'s impls bound `Copy` beside their own trait, as reading it copies: its records
        // are built of the trait's alone, and its `Clone` of the record `Copy` gives.
        let cell = matches!(ty.peel_references(), Type::Std(StdType::Cell, _));
        let atomic = matches!(ty.peel_references(), Type::Std(StdType::Atomic, _));
        let copied = |proof: &&Proof| {
            matches!(
                proof.trait_ref.trait_id,
                TraitId::Std(StdTrait::Copy | StdTrait::Clone)
            )
        };
        // A copy is made of the parts' copies, by their shapes, and never runs a clone; only a
        // clone that is no copy panics, and drops what it made.
        let copying = bound.trait_ref.trait_id == TraitId::Std(StdTrait::Copy);
        let cloning = member == TraitRecordMember::Clone && !copying;
        let records: Option<Vec<_>> = nested
            .iter()
            .filter(|proof| !(identity && proof.trait_ref.trait_id == TraitId::Std(StdTrait::Eq)))
            .filter(|proof| {
                !guard || matches!(proof.trait_ref.trait_id, TraitId::Std(StdTrait::Fmt(_)))
            })
            .filter(|proof| !cell || member == TraitRecordMember::Clone || !copied(proof))
            .filter(|proof| {
                !atomic || proof.trait_ref.trait_id != TraitId::Std(StdTrait::AtomicPrimitive)
            })
            // A clone is made by the parts' clones, and a `Cow`'s by the `ToOwned` it is bounded
            // by.
            .filter(|proof| {
                if copying {
                    proof.trait_ref.trait_id == TraitId::Std(StdTrait::Copy)
                } else {
                    !cloning
                        || matches!(
                            proof.trait_ref.trait_id,
                            TraitId::Std(StdTrait::Clone | StdTrait::ToOwned)
                        )
                }
            })
            .take(if cell && member == TraitRecordMember::Clone {
                1
            } else {
                usize::MAX
            })
            .map(|proof| match proof.trait_ref.trait_id {
                _ if matches!(ty.peel_references(), Type::Std(StdType::Cow, _)) => {
                    let first = nested
                        .first()
                        .is_some_and(|first| std::ptr::eq(first, proof));
                    self.cow_part_record(proof, first, span)
                }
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
                    | StdTrait::FmtWrite
                    | StdTrait::IoWrite
                    | StdTrait::IoRead
                    | StdTrait::BufRead
                    | StdTrait::Seek
                    | StdTrait::BuildHasher
                    | StdTrait::Default
                    | StdTrait::StructuralPartialEq
                    | StdTrait::TrivialClone
                    | StdTrait::Iterator
                    | StdTrait::Freeze
                    | StdTrait::Tuple
                    | StdTrait::FusedIterator
                    | StdTrait::TrustedLen
                    | StdTrait::Sized
                    | StdTrait::MetaSized
                    | StdTrait::Send
                    | StdTrait::UnwindSafe
                    | StdTrait::RefUnwindSafe
                    | StdTrait::Sync
                    | StdTrait::Unpin
                    | StdTrait::ConstParamTy
                    | StdTrait::DerefPure
                    | StdTrait::AtomicPrimitive
                    | StdTrait::Any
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
                    | StdTrait::Try
                    | StdTrait::FromResidual
                    | StdTrait::Residual
                    | StdTrait::Future
                    | StdTrait::Fn
                    | StdTrait::FnMut
                    | StdTrait::FnOnce
                    | StdTrait::Error
                    | StdTrait::Destruct
                    | StdTrait::View(_)
                    | StdTrait::ToString
                    | StdTrait::ToOwned
                    | StdTrait::DoubleEndedIterator
                    | StdTrait::ExactSizeIterator
                    | StdTrait::Sum
                    | StdTrait::Product
                    | StdTrait::Extend
                    | StdTrait::RangeBounds
                    | StdTrait::SliceIndex
                    | StdTrait::Termination
                    | StdTrait::Wake
                    | StdTrait::LocalWake
                    | StdTrait::Descriptor(_),
                )
                | TraitId::User(_) => self.trait_record(proof, span),
            })
            .collect();
        let records = records?;
        // A clone that panics drops the clones already made, with their glue.
        let glue = |part: Option<&Type>| part.and_then(|part| self.drop_function(part));
        match ty.peel_references() {
            held if cloning && held_clone(held) && !self.celled_box_type(held) => {
                self.held_clone_record(held, records.into_iter().next()?, span)
            }
            Type::Tuple(parts) => {
                let mut arguments = vec![self.js.array(records)];
                if cloning && parts.iter().any(|part| self.needs_drop(part)) {
                    arguments.push(
                        self.js.array(
                            parts.iter().map(|part| {
                                glue(Some(part)).unwrap_or_else(|| self.js.undefined())
                            }),
                        ),
                    );
                }
                // The record is of the tuple it is given, which its parts' cannot name.
                Some(self.js.call_typed(
                    self.runtime_member(RuntimeValue::Tuple, member.as_str()),
                    vec![self.compile_type(ty.peel_references())],
                    arguments,
                ))
            }
            Type::Array { element, length } if member == TraitRecordMember::Default => {
                let record = records.into_iter().next()?;
                let count = self.array_length(length, span)?;
                let mut arguments = vec![record, count];
                arguments.extend(glue(Some(element)));
                Some(self.js.call(
                    self.runtime_member(RuntimeValue::Vec, "ArrayDefault"),
                    arguments,
                ))
            }
            Type::Array { element, .. } => self.sequence_record(
                member,
                records,
                cloning.then(|| glue(Some(element))).flatten(),
                cloning.then_some(StdPanicSite::Slices(SlicesSite::ArrayCloneElement)),
            ),
            Type::Slice(element) => self.sequence_record(
                member,
                records,
                cloning.then(|| glue(Some(element))).flatten(),
                cloning.then_some(StdPanicSite::Collections(CollectionsSite::VecCloneElement)),
            ),
            Type::Std(StdType::Vec, arguments) => self.sequence_record(
                member,
                records,
                cloning.then(|| glue(arguments.first())).flatten(),
                cloning.then_some(StdPanicSite::Collections(CollectionsSite::VecCloneElement)),
            ),
            // A box that is a cell reads its value's record through the cell.
            Type::Std(StdType::Box, held) if self.celled_box_type(ty) => {
                let record = records.into_iter().next()?;
                // What writes, reads, seeks, hashes into or polls the value takes its place,
                // which the cell is, or the object in it.
                let placed = !held.first().is_some_and(|held| self.cell_of_object(held));
                if placed
                    && matches!(
                        member,
                        TraitRecordMember::FmtWrite
                            | TraitRecordMember::IoWrite
                            | TraitRecordMember::IoRead
                            | TraitRecordMember::BufRead
                            | TraitRecordMember::Seek
                            | TraitRecordMember::Hasher
                            | TraitRecordMember::Future
                    )
                {
                    return Some(record);
                }
                let fmt = RefRecordMethod::Fmt.as_str();
                let through = [
                    (TraitRecordMember::Clone, RuntimeValue::Ptr, "CellClone"),
                    (TraitRecordMember::Default, RuntimeValue::Ptr, "CellDefault"),
                    (TraitRecordMember::Error, RuntimeValue::Ptr, "CellError"),
                    (TraitRecordMember::Debug, RuntimeValue::RefRecord, fmt),
                    (TraitRecordMember::Display, RuntimeValue::RefRecord, fmt),
                    (TraitRecordMember::Binary, RuntimeValue::RefRecord, fmt),
                    (TraitRecordMember::Octal, RuntimeValue::RefRecord, fmt),
                    (TraitRecordMember::LowerHex, RuntimeValue::RefRecord, fmt),
                    (TraitRecordMember::UpperHex, RuntimeValue::RefRecord, fmt),
                    (TraitRecordMember::LowerExp, RuntimeValue::RefRecord, fmt),
                    (TraitRecordMember::UpperExp, RuntimeValue::RefRecord, fmt),
                    (
                        TraitRecordMember::PartialEq,
                        RuntimeValue::RefRecord,
                        RefRecordMethod::PartialEq.as_str(),
                    ),
                    (
                        TraitRecordMember::PartialOrd,
                        RuntimeValue::RefRecord,
                        RefRecordMethod::PartialOrd.as_str(),
                    ),
                    (
                        TraitRecordMember::Ord,
                        RuntimeValue::RefRecord,
                        RefRecordMethod::Ord.as_str(),
                    ),
                    (
                        TraitRecordMember::Hash,
                        RuntimeValue::RefRecord,
                        RefRecordMethod::Hash.as_str(),
                    ),
                ]
                .into_iter()
                .find_map(|(read, namespace, method)| {
                    (read == member).then_some((namespace, method))
                });
                let Some((namespace, method)) = through else {
                    self.error(
                        span,
                        "rydshift: a trait of a box whose address the crate reads, other than those of its value it writes, compares, hashes, clones and makes",
                    );
                    return None;
                };
                // A clone written over the value drops what it held.
                let glue = cloning.then(|| glue(held.first())).flatten();
                Some(self.js.call(
                    self.runtime_member(namespace, method),
                    std::iter::once(record).chain(glue),
                ))
            }
            Type::Std(StdType::Box, _) => records.into_iter().next(),
            // The value it holds, whose impls its derived ones are, but for `Debug`, as an
            // `UnsafeCell`'s default is its value's.
            Type::Std(StdType::ManuallyDrop | StdType::UnsafeCell, _)
                if member != TraitRecordMember::Debug =>
            {
                records.into_iter().next()
            }
            // Its `Debug` writes none of what it holds, the same record whatever that is.
            Type::Std(StdType::UnsafeCell, _) => {
                Some(self.runtime_member(RuntimeValue::UnsafeCell, member.as_str()))
            }
            Type::Std(StdType::Waker | StdType::LocalWaker, _)
                if !matches!(member, TraitRecordMember::Clone | TraitRecordMember::Debug) =>
            {
                None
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
                // A `ControlFlow` is held as the result of what it continues and breaks with, and
                // its type orders them so: its parts' records, in its impls' order, go the other
                // way round.
                let mut records = records;
                if *std_type == StdType::ControlFlow {
                    records.reverse();
                }
                // An empty hash map grows by the size of its entries, in groups of the target's.
                records.extend(self.site_layouts(bound.layouts, span));
                if member == TraitRecordMember::Default
                    && *std_type == StdType::Atomic
                    && let Some(Type::Int(integer)) = arguments.first()
                {
                    records
                        .push(self.runtime(RuntimeValue::of_int(*integer, self.program.integers)));
                }
                // An `AtomicPtr`'s `Debug` writes its pointer's address.
                if member == TraitRecordMember::Debug
                    && *std_type == StdType::Atomic
                    && let Some(pointer @ Type::RawPointer { .. }) = arguments.first()
                {
                    records.extend(self.pointer_record(member, pointer, None, span));
                }
                if member == TraitRecordMember::Default
                    && matches!(std_type, StdType::HashMap | StdType::HashSet)
                {
                    records.push(self.table_group());
                }
                if cloning && matches!(std_type, StdType::HashMap | StdType::BTreeMap) {
                    records.extend(self.entry_glue(arguments.first(), arguments.get(1)));
                } else if cloning
                    && matches!(
                        std_type,
                        StdType::VecDeque
                            | StdType::BinaryHeap
                            | StdType::HashSet
                            | StdType::BTreeSet
                            | StdType::LinkedList
                            | StdType::Option
                            | StdType::Reverse
                    )
                {
                    records.extend(glue(arguments.first()));
                } else if cloning && *std_type == StdType::Result {
                    // `clone_from` drops the payload of the variant it replaces.
                    records.push(glue(arguments.first()).unwrap_or_else(|| self.js.undefined()));
                    records.extend(glue(arguments.get(1)));
                }
                let member_name = if member == TraitRecordMember::Default
                    && *std_type == StdType::Atomic
                    && arguments
                        .first()
                        .is_some_and(|argument| argument == &Type::Bool)
                {
                    "DefaultBool"
                } else if member == TraitRecordMember::Default
                    && *std_type == StdType::Atomic
                    && matches!(arguments.first(), Some(Type::RawPointer { .. }))
                {
                    "DefaultPtr"
                } else if member == TraitRecordMember::Debug && *std_type == StdType::ControlFlow {
                    "DebugControlFlow"
                } else if cloning && *std_type == StdType::ControlFlow {
                    // It derives `Clone`: its `clone_from` is the provided one.
                    "CloneControlFlow"
                } else if member == TraitRecordMember::Display
                    && *std_type == StdType::Cow
                    && arguments.first() == Some(&Type::Str)
                {
                    // `to_string` of a `Cow<str>` is a copy of its text, as the standard
                    // library specializes it.
                    "DisplayText"
                } else {
                    member.as_str()
                };
                Some(self.js.call_typed(
                    self.runtime_member(namespace, member_name),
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
            | Type::RawPointer { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..) => None,
        }
    }

    /// The record of an array, a slice or a vector, from its element's, with the glue a clone
    /// that panics drops the clones already made with.
    fn sequence_record(
        &self,
        member: TraitRecordMember,
        records: Vec<JsExpression<'a>>,
        element_glue: Option<JsExpression<'a>>,
        clone_site: Option<StdPanicSite>,
    ) -> Option<JsExpression<'a>> {
        let record = records.into_iter().next()?;
        let mut arguments = vec![record];
        if member == TraitRecordMember::PartialEq {
            arguments.push(self.std_location(StdPanicSite::Slices(SlicesSite::SliceNeElement)));
        } else if let Some(site) = clone_site {
            arguments.push(element_glue.unwrap_or_else(|| self.js.undefined()));
            arguments.push(self.std_location(site));
        } else {
            arguments.extend(element_glue);
        }
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Vec, member.as_str()),
            arguments,
        ))
    }
}

fn default_iterator(ty: &Type) -> bool {
    matches!(
        ty.peel_references(),
        Type::Std(StdType::SliceIter | StdType::SliceIterMut, _)
            | Type::Std(
                StdType::Iterated(StdIterator::Owning(Owner::Vec) | StdIterator::Empty),
                _,
            )
    )
}
