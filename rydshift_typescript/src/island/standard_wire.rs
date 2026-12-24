//! The codecs of the standard library's types. An island's half of a codec is fixed, so what
//! crosses to one is what its Rust half reads; a worker's message is read back by the program
//! itself, and carries the rest of the standard library's values (`island/messages.ts`).

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type, Tys};

use super::super::TsCodegen;
use super::super::runtime::island::IslandMember;
use super::super::runtime::types::RuntimeType;
use super::carried::standard::carried;
use super::carried::{Carried, Half, Lent, Linked, Message, Shared, Value};
use super::wire::{Crossing, untyped};

impl<'a> TsCodegen<'_, 'a> {
    /// The codec of `ty`, the standard type `standard` at `arguments`.
    pub(super) fn standard_wire(
        &self,
        standard: StdType,
        ty: &Type,
        arguments: &[Type],
        crossing: Crossing<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let part = |index: usize| match arguments.get(index) {
            Some(argument) => self.crossing_wire(argument, crossing, span),
            None => self.uncrossed(span, crossing, "a standard type without its type arguments"),
        };
        // A mutable reference a cell holds is the cell's to number, wherever the cell crosses,
        // and never a place among what the call lent.
        let held = |index: usize| {
            let outer = self.answer_lent.replace(None);
            let codec = part(index);
            self.answer_lent.replace(outer);
            codec
        };
        if standard == StdType::Box && self.boxed_text_cell(ty) {
            return self.island_member(IslandMember::BoxedText);
        }
        if standard == StdType::Box && self.celled_box_type(ty) {
            return self
                .js
                .call(self.island_member(IslandMember::Boxed), [part(0)]);
        }
        match (carried(standard), crossing) {
            (Carried::Held, _) => part(0),
            (Carried::Shared(shared), _) => self.shared_wire(shared, arguments, crossing, span),
            // An iterator's codec makes the adapter of its kind, which the runtime types as any
            // iterator of its item: the codec is of the adapter `ty` is.
            (Carried::Message(message), Crossing::Message(proofs)) if message.is_iterator() => {
                JsExpression::new_ts_as_expression(
                    SPAN,
                    self.message_only_wire(message, ty, arguments, proofs, span),
                    self.runtime_type_with_arguments(
                        RuntimeType::Wire,
                        vec![self.compile_type(ty)],
                    ),
                    &self.js,
                )
            }
            (Carried::Message(Message::Cell), Crossing::Island) => self.js.call(
                self.island_member(IslandMember::LinkedCell),
                [self.island_instance(), held(0)],
            ),
            (Carried::Message(Message::RefCell), Crossing::Island) => self.js.call(
                self.island_member(IslandMember::LinkedRefCell),
                [self.island_instance(), held(0)],
            ),
            (
                Carried::Message(once @ (Message::OnceCell | Message::OnceLock)),
                Crossing::Island,
            ) => self.js.call(
                self.island_member(IslandMember::LinkedOnce),
                [
                    self.island_instance(),
                    held(0),
                    self.js.string(if matches!(once, Message::OnceCell) {
                        "cell"
                    } else {
                        "lock"
                    }),
                ],
            ),
            (Carried::Value(lock @ (Value::Mutex | Value::RwLock)), Crossing::Island) => {
                self.js.call(
                    self.island_member(if matches!(lock, Value::Mutex) {
                        IslandMember::LinkedMutex
                    } else {
                        IslandMember::LinkedRwLock
                    }),
                    [self.island_instance(), held(0)],
                )
            }
            (Carried::Value(Value::Atomic), Crossing::Island) => match arguments.first() {
                Some(held) => self.js.call(
                    self.island_member(IslandMember::LinkedAtomic),
                    [self.island_instance(), part(0), self.atomic_maker(held)],
                ),
                None => self.uncrossed(span, crossing, "an atomic without its type argument"),
            },
            (Carried::Message(message), Crossing::Message(proofs)) => {
                self.message_only_wire(message, ty, arguments, proofs, span)
            }
            (Carried::Value(value), Crossing::Message(proofs)) => {
                self.value_wire(value, ty, arguments, proofs, span)
            }
            // A payload of the program's stays the program's, held by the island's host.
            (Carried::Value(Value::IoError), Crossing::Island) => self.js.call(
                self.island_member(IslandMember::IslandIoError),
                [self.island_instance()],
            ),
            (Carried::Value(Value::FromUtf8Error), Crossing::Island) => {
                self.island_member(IslandMember::IslandFromUtf8Error)
            }
            // The status `to_i32` reads, which the runtime holds an exit code as.
            (Carried::Value(Value::ExitCode), Crossing::Island) => {
                self.crossing_wire(&Type::Int(IntType::I32), crossing, span)
            }
            (Carried::Linked(linked), Crossing::Island) => self.js.call(
                self.island_member(match linked {
                    Linked::Strong => IslandMember::Shared,
                    Linked::Weak => IslandMember::Weak,
                }),
                [self.island_instance(), part(0)]
                    .into_iter()
                    .chain(self.shared_kind(arguments)),
            ),
            // A buffer of vectored io the island hands the program is the bytes it views.
            (Carried::Message(Message::IoSlice), Crossing::Island) => self.crossing_wire(
                &Type::Reference {
                    mutable: false,
                    pointee: Ty::new(Type::Slice(Ty::new(Type::Int(IntType::U8)))),
                },
                crossing,
                span,
            ),
            (Carried::Message(_) | Carried::Value(_), Crossing::Island)
            | (Carried::Linked(_), Crossing::Message(_))
            | (Carried::Uncrossed, _) => self.uncrossed(
                span,
                crossing,
                "a value of the standard library with no bytes to cross as there",
            ),
        }
    }

    /// The codec both an island and a worker's message cross a standard type by.
    fn shared_wire(
        &self,
        shared: Shared,
        arguments: &[Type],
        crossing: Crossing<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let part = |index: usize| match arguments.get(index) {
            Some(argument) => self.crossing_wire(argument, crossing, span),
            None => self.uncrossed(span, crossing, "a standard type without its type arguments"),
        };
        let proofs = match crossing {
            Crossing::Island => self.krate.island_proofs.as_slice(),
            Crossing::Message(proofs) => proofs,
        };
        let record = |trait_id: StdTrait, index: usize| match arguments.get(index) {
            Some(argument) => self.kept_record(proofs, trait_id, argument, span),
            None => self.js.undefined(),
        };
        let member = |member: IslandMember, parts: Vec<JsExpression<'a>>| {
            self.js.call(self.island_member(member), parts)
        };
        match shared {
            Shared::String if self.holds_string_objects() => {
                self.island_member(IslandMember::RustString)
            }
            Shared::String => self.island_member(IslandMember::String),
            Shared::FmtError => self.island_member(IslandMember::FmtError),
            Shared::PhantomData => self.island_member(IslandMember::Unit),
            Shared::Vec => member(IslandMember::OwnedVec, vec![part(0)]),
            Shared::Option => member(IslandMember::Option, vec![part(0)]),
            Shared::Result => member(IslandMember::Result, vec![part(0), part(1)]),
            Shared::Ordering => {
                let names = self.js.array(
                    ["Less", "Equal", "Greater"]
                        .into_iter()
                        .map(|name| self.js.string(name)),
                );
                self.js.call_typed(
                    self.island_member(IslandMember::Names),
                    vec![self.runtime_type(RuntimeType::Ordering)],
                    [names],
                )
            }
            Shared::OsBytes => self.island_member(IslandMember::OsBytes),
            Shared::OsBuffer => self.island_member(IslandMember::OsBuffer),
            // What it borrows is a reference to that, which keeps its place where the crate's do.
            Shared::Cow => {
                let borrowed = match arguments.first() {
                    Some(lent) if self.addressed_pointee(lent) => {
                        let lent = Type::Reference {
                            mutable: false,
                            pointee: lent.clone().into(),
                        };
                        self.crossing_wire(&lent, crossing, span)
                    }
                    Some(_) | None => part(0),
                };
                member(IslandMember::Cow, vec![borrowed, part(1)])
            }
            // A range of the ends that crossed is made as the program makes one of its type.
            Shared::Range => {
                let Some(element) = arguments.first() else {
                    return self.uncrossed(span, crossing, "a range of no type");
                };
                let start = self.names.borrow_mut().fresh("start");
                let end = self.names.borrow_mut().fresh("end");
                let made = self.range_of(element, vec![self.js.ident(&start), self.js.ident(&end)]);
                let make = self
                    .js
                    .arrow_expr(vec![untyped(&start), untyped(&end)], made);
                member(IslandMember::Range, vec![part(0), make])
            }
            Shared::BTreeMap => member(
                IslandMember::BtreeMap,
                vec![part(0), part(1), record(StdTrait::Ord, 0)],
            ),
            Shared::BTreeSet => member(
                IslandMember::BtreeSet,
                vec![part(0), record(StdTrait::Ord, 0)],
            ),
            Shared::RandomState => self.island_member(IslandMember::RandomState),
            Shared::Duration => self.island_member(IslandMember::Duration),
            Shared::IpAddr => self.island_member(IslandMember::IpAddr),
            Shared::Ipv4Addr => self.island_member(IslandMember::Ipv4Addr),
            Shared::Ipv6Addr => self.island_member(IslandMember::Ipv6Addr),
            Shared::SocketAddr => self.island_member(IslandMember::SocketAddr),
            Shared::SocketAddrV4 => self.island_member(IslandMember::SocketAddrV4),
            Shared::SocketAddrV6 => self.island_member(IslandMember::SocketAddrV6),
            Shared::HashSet => member(
                IslandMember::HashSet,
                vec![
                    part(0),
                    part(1),
                    record(StdTrait::Hash, 0),
                    record(StdTrait::PartialEq, 0),
                    record(StdTrait::BuildHasher, 1),
                    self.table_group(),
                ],
            ),
            Shared::HashMap => member(
                IslandMember::HashMap,
                vec![
                    part(0),
                    part(1),
                    part(2),
                    record(StdTrait::Hash, 0),
                    record(StdTrait::PartialEq, 0),
                    record(StdTrait::BuildHasher, 2),
                    self.table_group(),
                ],
            ),
            Shared::VecDeque => member(IslandMember::VecDeque, vec![part(0)]),
            Shared::LinkedList => member(IslandMember::LinkedList, vec![part(0)]),
            Shared::BinaryHeap => member(
                IslandMember::BinaryHeap,
                vec![part(0), record(StdTrait::PartialOrd, 0)],
            ),
            Shared::Reverse => member(IslandMember::Reverse, vec![part(0)]),
            Shared::Bound => member(IslandMember::Bound, vec![part(0)]),
            Shared::Poll => member(IslandMember::Poll, vec![part(0)]),
            Shared::BuildHasherDefault => self.island_member(IslandMember::BuildHasherDefault),
            Shared::RangeFull => self.island_member(IslandMember::RangeFull),
            Shared::RangeTo => member(IslandMember::RangeTo, vec![part(0)]),
            Shared::RangeToInclusive => member(IslandMember::RangeToInclusive, vec![part(0)]),
            // A range of the ends a message carries is made as the program makes one of its type.
            Shared::RangeInclusive => {
                let Some(element) = arguments.first() else {
                    return self.uncrossed(span, crossing, "a range of no type");
                };
                let start = self.names.borrow_mut().fresh("start");
                let end = self.names.borrow_mut().fresh("end");
                let values = vec![self.js.ident(&start), self.js.ident(&end)];
                let made = self.inclusive_range_of(Some(element), values);
                let make = self
                    .js
                    .arrow_expr(vec![untyped(&start), untyped(&end)], made);
                member(IslandMember::RangeInclusive, vec![part(0), make])
            }
            Shared::RangeFrom => {
                let Some(element) = arguments.first() else {
                    return self.uncrossed(span, crossing, "a range of no type");
                };
                let start = self.names.borrow_mut().fresh("start");
                let made = self.range_from_of(element, self.js.ident(&start));
                let make = self.js.arrow_expr(vec![untyped(&start)], made);
                member(IslandMember::RangeFrom, vec![part(0), make])
            }
        }
    }

    /// The record of `trait_id` for `ty` a collection that crosses keeps, or `undefined` where
    /// `ty` has none and so the collection was never given a value to ask it of.
    pub(super) fn kept_record(
        &self,
        proofs: &[rydshift_ir::call::Proof],
        trait_id: StdTrait,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        proofs
            .iter()
            .find(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(trait_id) && proof.trait_ref.self_ty == *ty
            })
            .and_then(|proof| self.trait_record(proof, span))
            .or_else(|| self.codec_record(ty, trait_id, span))
            .unwrap_or_else(|| self.js.undefined())
    }

    /// The codec of a standard type only a worker's message carries.
    fn message_only_wire(
        &self,
        message: Message,
        ty: &Type,
        arguments: &[Type],
        proofs: &[rydshift_ir::call::Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let crossing = Crossing::Message(proofs);
        let part = |index: usize| match arguments.get(index) {
            Some(argument) => self.crossing_wire(argument, crossing, span),
            None => self.uncrossed(span, crossing, "a standard type without its type arguments"),
        };
        let record = |trait_id: StdTrait, index: usize| match arguments.get(index) {
            Some(argument) => self.kept_record(proofs, trait_id, argument, span),
            None => self.js.undefined(),
        };
        let member = |member: IslandMember, parts: Vec<JsExpression<'a>>| {
            self.js.call(self.island_member(member), parts)
        };
        let element = arguments.first();
        match message {
            Message::Cell => member(IslandMember::Cell, vec![part(0)]),
            Message::RefCell => member(IslandMember::RefCell, vec![part(0)]),
            Message::OnceCell => member(IslandMember::OnceCell, vec![part(0)]),
            Message::OnceLock => member(IslandMember::OnceLock, vec![part(0)]),
            Message::LazyCell => member(IslandMember::LazyCell, vec![part(0), part(1)]),
            Message::LazyLock => member(IslandMember::LazyLock, vec![part(0), part(1)]),
            // What a buffer of vectored io lends crosses as a byte slice does.
            Message::IoSlice => self.crossing_wire(
                &Type::Reference {
                    mutable: false,
                    pointee: Ty::new(Type::Slice(Ty::new(Type::Int(IntType::U8)))),
                },
                crossing,
                span,
            ),
            Message::Cursor => member(IslandMember::Cursor, vec![part(0)]),
            Message::IoTake => member(IslandMember::IoTake, vec![part(0)]),
            Message::IoChain => member(IslandMember::IoChain, vec![part(0), part(1)]),
            Message::BufReader => member(IslandMember::BufReader, vec![part(0)]),
            // A buffered writer is made again writing through its writer's record.
            Message::BufWriter | Message::LineWriter => {
                let held = arguments.first();
                let reach = held.map_or_else(|| self.js.undefined(), |held| self.reach(held));
                let made = if message == Message::BufWriter {
                    IslandMember::BufWriter
                } else {
                    IslandMember::LineWriter
                };
                member(made, vec![part(0), record(StdTrait::IoWrite, 0), reach])
            }
            Message::IntoInnerError => member(
                IslandMember::IntoInnerError,
                vec![
                    part(0),
                    self.crossing_wire(
                        &Type::Std(StdType::IoError, Tys::new(Vec::new())),
                        crossing,
                        span,
                    ),
                ],
            ),
            Message::WriterPanicked => self.island_member(IslandMember::WriterPanicked),
            // A stepped iterator's sources are known as the program runs: the runtime writes each
            // by its kind, handed what crosses of the items each kind may yield.
            Message::SteppedIter => match ty.iterator_item() {
                Some(item) => member(
                    IslandMember::SteppedIter,
                    vec![self.stepped_items(item, &[ty], proofs, span)],
                ),
                None => self.uncrossed(span, crossing, "an iterator without its item"),
            },
            // What lends elements yields references to them, and text's iterators its characters,
            // its bytes, or each character beside the byte it starts at.
            Message::LentIter(lent) => {
                let lent_type = |element: &Type| Type::Reference {
                    mutable: false,
                    pointee: Ty::new(element.clone()),
                };
                let item = match lent {
                    Lent::Chars => Some(Type::Char),
                    Lent::Bytes => Some(Type::Int(IntType::U8)),
                    Lent::CharIndices => Some(Type::Tuple(Tys::new(vec![
                        Type::Int(IntType::Usize),
                        Type::Char,
                    ]))),
                    Lent::Elements | Lent::Keys => element.map(lent_type),
                    Lent::Values => arguments.get(1).map(lent_type),
                    Lent::Entries => match arguments {
                        [key, value, ..] => Some(Type::Tuple(Tys::new(vec![
                            lent_type(key),
                            lent_type(value),
                        ]))),
                        [] | [_] => None,
                    },
                    Lent::Pieces => {
                        element.map(|element| lent_type(&Type::Slice(Ty::new(element.clone()))))
                    }
                    Lent::TextPieces => Some(lent_type(&Type::Str)),
                };
                match item {
                    Some(item) => member(
                        IslandMember::SteppedIter,
                        vec![self.stepped_items(&item, &[ty], proofs, span)],
                    ),
                    None => self.uncrossed(span, crossing, "a lending iterator without its item"),
                }
            }
            Message::MapIntoIter => {
                let entry = Type::Tuple(Tys::new(arguments.get(..2).unwrap_or_default().to_vec()));
                let glue = self
                    .drop_function(&entry)
                    .unwrap_or_else(|| self.js.undefined());
                member(
                    IslandMember::ArrayIter,
                    vec![self.crossing_wire(&entry, crossing, span), glue],
                )
            }
            // A map's keys or values by value hold the entries left, each half dropped by its glue.
            Message::MapIntoHalf(half) => {
                let entry = Type::Tuple(Tys::new(arguments.get(..2).unwrap_or_default().to_vec()));
                let glue = |held: Option<&Type>| {
                    held.and_then(|held| self.drop_function(held))
                        .unwrap_or_else(|| self.js.undefined())
                };
                let entries = member(
                    IslandMember::ArrayIter,
                    vec![
                        self.crossing_wire(&entry, crossing, span),
                        glue(Some(&entry)),
                    ],
                );
                let made = match half {
                    Half::Keys => IslandMember::MapKeys,
                    Half::Values => IslandMember::MapValues,
                };
                member(
                    made,
                    vec![entries, glue(arguments.first()), glue(arguments.get(1))],
                )
            }
            Message::OwningIter => {
                let glue = element
                    .and_then(|held| self.drop_function(held))
                    .unwrap_or_else(|| self.js.undefined());
                member(IslandMember::ArrayIter, vec![part(0), glue])
            }
            Message::FsTryLockError => member(
                IslandMember::FsTryLockError,
                vec![self.crossing_wire(
                    &Type::Std(StdType::IoError, Tys::new(Vec::new())),
                    crossing,
                    span,
                )],
            ),
            Message::LocalKey => self.js.call_typed(
                self.island_member(IslandMember::LocalKey),
                arguments
                    .first()
                    .map(|held| self.compile_type(held))
                    .into_iter()
                    .collect(),
                [],
            ),
        }
    }
}
