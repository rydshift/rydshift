//! Standard library algebraic data types.

use rustc_middle::ty::{AdtDef, GenericArgsRef, IsRigid, Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::std_item::iterator_type::{NamedTypes, StdIterator};
use rydshift_ir::std_item::sync::holds_receiver;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;
use rydshift_ir::types::{StdAssociatedType, Tys};

use super::super::Resolver;
use super::super::classify::scan::has_needs;
use super::super::paths::{is_cow, is_erased_runtime_type, is_transparent_wrapper, std_path};
use super::super::selection::{reveal_opaque, std_trait_def};

impl<'tcx> Resolver<'tcx> {
    pub(super) fn std_adt_type(
        &self,
        adt: &AdtDef<'tcx>,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Type {
        if is_transparent_wrapper(self.tcx, adt.did())
            && let Some(wrapped) = args.types().next()
        {
            return self.resolve_type(wrapped, span);
        }
        // A `Cow` borrows or owns, which the runtime tells apart.
        if is_cow(self.tcx, adt.did()) {
            let Some(borrowed) = args.types().next() else {
                return self.unresolved_type(ty, span);
            };
            let owned = self.owned_type(borrowed, span);
            return Type::Std(
                StdType::Cow,
                Tys::new(vec![self.resolve_type(borrowed, span), owned]),
            );
        }
        let path = std_path(self.tcx, adt.did());
        // `future::ready`'s future is a future of what it holds, which it drops unpolled.
        if path == "core::future::ready::Ready"
            && let Some(held) = args.types().next()
        {
            let output = self.resolve_type(held, span);
            let mut arguments = vec![output.clone()];
            if held.needs_drop(self.tcx, self.typing_env()) {
                arguments.push(output);
            }
            return Type::Std(StdType::Future, Tys::new(arguments));
        }
        match StdType::parse(&path) {
            Some(kind @ (StdType::Peekable | StdType::VecSplice)) => self
                .std_iterator_type(kind, ty, span)
                .unwrap_or_else(|| self.unresolved_type(ty, span)),
            Some(std_type) => {
                // An address of either version is one of the two it may hold.
                if std_type == StdType::IpAddr {
                    return Type::Std(
                        StdType::IpAddr,
                        Tys::new(vec![
                            Type::Std(StdType::Ipv4Addr, Tys::new(Vec::new())),
                            Type::Std(StdType::Ipv6Addr, Tys::new(Vec::new())),
                        ]),
                    );
                }
                if std_type == StdType::SocketAddr {
                    return Type::Std(
                        StdType::SocketAddr,
                        Tys::new(vec![
                            Type::Std(StdType::SocketAddrV4, Tys::new(Vec::new())),
                            Type::Std(StdType::SocketAddrV6, Tys::new(Vec::new())),
                        ]),
                    );
                }
                let arity = match std_type {
                    StdType::Option | StdType::Discriminant | StdType::NonZero => 1,
                    StdType::OnceCell | StdType::OnceLock => 1,
                    StdType::Cursor | StdType::IoTake => 1,
                    // The type of the elements it lends.
                    StdType::BorrowedBuf | StdType::BorrowedCursor => 1,
                    // Each of the reader or writer it wraps, and a writer's error of its writer.
                    StdType::BufReader
                    | StdType::BufWriter
                    | StdType::LineWriter
                    | StdType::IntoInnerError => 1,
                    StdType::WriterPanicked | StdType::IoSlice | StdType::IoSliceMut => 0,
                    StdType::IoChain => 2,
                    StdType::SeekFrom | StdType::IoEmpty | StdType::IoRepeat | StdType::IoSink => 0,
                    // A lazy cell's closure is a value it holds, which its drop drops.
                    StdType::LazyCell | StdType::LazyLock => 2,
                    StdType::Result | StdType::ControlFlow => 2,
                    StdType::Vec
                    | StdType::SliceIter
                    | StdType::SliceIterMut
                    | StdType::OptionIter => 1,
                    StdType::VecSplice | StdType::Windows | StdType::Chunks => 1,
                    StdType::RangeInclusive => 1,
                    StdType::Range => 1,
                    StdType::RangeFrom => 1,
                    StdType::Box
                    | StdType::Rc
                    | StdType::Weak
                    | StdType::Mutex
                    | StdType::MutexGuard
                    | StdType::RwLock
                    | StdType::RwLockReadGuard
                    | StdType::RwLockWriteGuard
                    | StdType::PoisonError
                    | StdType::TryLockError
                    | StdType::Cell
                    | StdType::RefCell
                    | StdType::Ref
                    | StdType::RefMut
                    | StdType::MaybeUninit
                    | StdType::ManuallyDrop
                    | StdType::UnsafeCell => 1,
                    StdType::String
                    | StdType::FmtArguments
                    | StdType::FmtArgument
                    | StdType::ExitCode
                    | StdType::Stdout
                    | StdType::StdoutLock
                    | StdType::Stderr
                    | StdType::StderrLock
                    | StdType::Stdin
                    | StdType::StdinLock => 0,
                    StdType::ParseIntError
                    | StdType::Utf8Error
                    | StdType::FromUtf8Error
                    | StdType::TryFromIntError
                    | StdType::TryFromCharError
                    | StdType::CharTryFromError
                    | StdType::TryFromSliceError
                    | StdType::Duration
                    | StdType::ParseFloatError
                    | StdType::ParseBoolError
                    | StdType::ParseCharError
                    | StdType::DecodeUtf16Error
                    | StdType::Utf8Chunk
                    | StdType::FpCategory
                    | StdType::IntErrorKind
                    | StdType::Ordering
                    | StdType::TypeId
                    | StdType::Assume
                    | StdType::Alignment
                    | StdType::AssertKind
                    | StdType::Chars
                    | StdType::CharToLowercase
                    | StdType::CharToUppercase
                    | StdType::Instant
                    | StdType::SystemTime
                    | StdType::SystemTimeError
                    | StdType::DefaultHasher
                    | StdType::RandomState
                    | StdType::RangeFull => 0,
                    StdType::BuildHasherDefault => 1,
                    StdType::PhantomData => 1,
                    StdType::Future => 1,
                    StdType::Context | StdType::ContextBuilder => 0,
                    StdType::Waker
                    | StdType::LocalWaker
                    | StdType::RawWaker
                    | StdType::RawWakerVTable => 0,
                    StdType::Poll => 1,
                    StdType::Bound | StdType::RangeView => 1,
                    StdType::Cow => 2,
                    StdType::Pin => 1,
                    StdType::CharIndices
                    | StdType::Bytes
                    | StdType::SplitWhitespace
                    | StdType::Lines => 0,
                    // A split keeps the pattern it searches by, which it owns.
                    StdType::StrSplit => 1,
                    StdType::FmtError
                    | StdType::Formatter
                    | StdType::Layout
                    | StdType::LayoutError
                    | StdType::DebugStruct
                    | StdType::DebugTuple
                    | StdType::DebugList
                    | StdType::DebugSet
                    | StdType::DebugMap => 0,
                    // A hash map or set keeps what builds its hashers.
                    StdType::HashMap => 3,
                    StdType::HashSet => 2,
                    StdType::BTreeMap => 2,
                    StdType::BTreeSet
                    | StdType::VecDeque
                    | StdType::LinkedList
                    | StdType::BinaryHeap
                    | StdType::PeekMut
                    | StdType::Reverse
                    | StdType::Wrapping
                    | StdType::Saturating
                    | StdType::AssertUnwindSafe => 1,
                    StdType::HashMapIntoIter
                    | StdType::HashMapIter
                    | StdType::MapValues
                    | StdType::MapKeys
                    | StdType::MapIntoKeys
                    | StdType::MapIntoValues
                    | StdType::BTreeMapRange => 2,
                    StdType::HashEntry(_) | StdType::BTreeEntry(_) => 2,
                    StdType::RangeTo => 1,
                    StdType::RangeToInclusive => 1,
                    StdType::Peekable | StdType::Iterator | StdType::Iterated(_) => 1,
                    // What a thread gives, what a channel carries, what an atomic holds and
                    // what each thread's own value is.
                    StdType::JoinHandle
                    | StdType::ScopedJoinHandle
                    | StdType::LocalKey
                    | StdType::Sender
                    | StdType::SyncSender
                    | StdType::Receiver
                    | StdType::SendError
                    | StdType::TrySendError
                    | StdType::Atomic => 1,
                    StdType::ThreadScope
                    | StdType::ThreadBuilder
                    | StdType::Thread
                    | StdType::ThreadId
                    | StdType::Condvar
                    | StdType::WaitTimeoutResult
                    | StdType::Barrier
                    | StdType::BarrierWaitResult
                    | StdType::RecvError
                    | StdType::BorrowError
                    | StdType::BorrowMutError
                    | StdType::TryRecvError
                    | StdType::RecvTimeoutError
                    | StdType::AtomicOrdering
                    | StdType::Ipv6MulticastScope
                    | StdType::IoError
                    | StdType::IoErrorKind
                    | StdType::IpAddr
                    | StdType::Ipv4Addr
                    | StdType::Ipv6Addr
                    | StdType::SocketAddr
                    | StdType::SocketAddrV4
                    | StdType::SocketAddrV6
                    | StdType::AddrParseError
                    | StdType::TryReserveError
                    | StdType::AccessError
                    | StdType::PanicHookInfo
                    | StdType::PanicLocation
                    | StdType::Path(_)
                    | StdType::CStr(_)
                    | StdType::Env(_)
                    | StdType::Fs(_)
                    | StdType::Process(_)
                    | StdType::ProcMacro(_)
                    | StdType::Once
                    | StdType::OnceState => 0,
                };
                let mut arguments: Vec<_> = args
                    .types()
                    .take(arity)
                    .map(|argument| {
                        // A `PhantomData` holds nothing of the type it names, whose name and
                        // identity are rustc's, so one no back end may express names no type.
                        if std_type == StdType::PhantomData && has_needs(self.tcx, argument) {
                            Type::Never
                        } else {
                            self.resolve_type(argument, span)
                        }
                    })
                    .collect();
                // The result-shaped representation orders Continue before Break.
                if std_type == StdType::ControlFlow {
                    arguments.reverse();
                }
                Type::Std(std_type, Tys::new(arguments))
            }
            // An iterator of a type the IR names keeps that name, which says what it is.
            None => self
                .std_iterator_type(
                    StdIterator::parse(&path).map_or(StdType::Iterator, StdType::Iterated),
                    ty,
                    span,
                )
                .unwrap_or_else(|| self.unresolved_type(ty, span)),
        }
    }

    /// The type of a standard iterator: what it yields, then what it owns. `None` when `ty`
    /// is not an iterator.
    fn std_iterator_type(&self, kind: StdType, ty: Ty<'tcx>, span: Span) -> Option<Type> {
        let tcx = self.tcx;
        let ty = reveal_opaque(tcx, ty);
        let typing_env = self.typing_env();
        let item = self.adapter_item(kind, ty)?;
        let item_type = self.resolve_type(item, span);
        let mut arguments = vec![item_type.clone()];
        if let StdType::Iterated(iterator) = kind {
            arguments.extend(self.named_types(iterator, ty, span)?);
        }
        // A peekable iterator names the iterator it peeks into.
        if kind == StdType::Peekable
            && let TyKind::Adt(_, args) = ty.kind()
        {
            arguments.push(self.resolve_type(args.types().next()?, span));
        }
        let named = arguments.len();
        self.owned_by_iterator(ty, span, &mut arguments);
        // An adapter may hold items it took from what it adapts: a peeked one, the rest of an
        // inner collection.
        if ty.needs_drop(tcx, typing_env)
            && item.needs_drop(tcx, typing_env)
            && !arguments
                .get(named..)
                .unwrap_or_default()
                .contains(&item_type)
        {
            arguments.push(item_type);
        }
        Some(Type::Std(kind, Tys::new(arguments)))
    }

    /// The types a back end names a standard iterator `iterator` of type `ty` by beside its
    /// item: what the iterator it adapts gives, then what its closure gives or what it keeps.
    fn named_types(&self, iterator: StdIterator, ty: Ty<'tcx>, span: Span) -> Option<Vec<Type>> {
        let TyKind::Adt(_, args) = ty.kind() else {
            return None;
        };
        // An allocator holds nothing and stands for nothing translated.
        let tcx = self.tcx;
        let unerased = || {
            args.types()
                .filter(move |argument| !is_erased_runtime_type(tcx, *argument))
        };
        let mut types = unerased();
        let mut named = match iterator.named_types() {
            NamedTypes::Item => Vec::new(),
            NamedTypes::Source => vec![self.iterator_item(types.next()?)?],
            NamedTypes::Held => vec![types.next()?],
            NamedTypes::Stepped => vec![self.pointed_element(ty)?],
            NamedTypes::SourceAndOutput | NamedTypes::SourceAndState => {
                let source = self.iterator_item(types.next()?)?;
                vec![source, types.next()?]
            }
        };
        let held: Vec<Ty<'tcx>> = unerased().take(iterator.held_arguments()).collect();
        if held.len() != iterator.held_arguments() {
            return None;
        }
        // The iterator each item is made into: of `FlatMap<I, U, F>`'s `U`, and of `Flatten`'s
        // item.
        let inner = if !iterator.names_inner() {
            None
        } else if iterator == StdIterator::FlatMap {
            Some(self.made_iterator(*held.get(1)?)?)
        } else {
            Some(self.made_iterator(self.iterator_item(*held.first()?)?)?)
        };
        named.extend(held);
        named.extend(inner);
        Some(
            named
                .into_iter()
                .map(|named| self.resolve_type(named, span))
                .collect(),
        )
    }

    /// The element of the slice a standard iterator's `phantom` field marks it as pointing into:
    /// `CStr::bytes`'s `c_char`, which the target defines.
    fn pointed_element(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let TyKind::Adt(adt, args) = ty.kind() else {
            return None;
        };
        let marker = adt
            .non_enum_variant()
            .fields
            .iter()
            .find(|field| field.name.as_str() == "phantom")?
            .ty(self.tcx, args)
            .skip_normalization();
        let TyKind::Adt(_, marked) = marker.kind() else {
            return None;
        };
        match marked.types().next()?.kind() {
            TyKind::Ref(_, pointee, _) => match pointee.kind() {
                TyKind::Slice(element) => Some(*element),
                _ => None,
            },
            _ => None,
        }
    }

    /// The types of the values a standard iterator owns: those of its type arguments that are
    /// dropped with it. An iterator it adapts counts for what that one owns, and so does the one
    /// a flattening adapter makes of each item; a closure counts where it owns what it captured,
    /// which the iterator drops as it is dropped.
    fn owned_by_iterator(&self, ty: Ty<'tcx>, span: Span, owned: &mut Vec<Type>) {
        let tcx = self.tcx;
        let typing_env = self.typing_env();
        if !ty.needs_drop(tcx, typing_env) {
            return;
        }
        let TyKind::Adt(adt, args) = ty.kind() else {
            return;
        };
        // A flattening adapter holds the iterator each item is made into, never the item: the
        // `U` of `FlatMap<I, U, F>`, and `Flatten`'s item, is what that iterator is made of.
        let iterator = StdIterator::parse(&std_path(tcx, adt.did()));
        let flattened = if iterator == Some(StdIterator::FlatMap) {
            args.types().nth(1)
        } else if iterator == Some(StdIterator::Flatten) {
            args.types()
                .next()
                .and_then(|source| self.iterator_item(source))
        } else {
            None
        };
        if let Some(iterable) = flattened {
            match self.made_iterator(iterable) {
                Some(inner) => self.owned_by_iterator_part(inner, span, owned),
                None => self.error(
                    span,
                    "rydshift: a flattening iterator of what is no `IntoIterator`",
                ),
            }
        }
        // A receiver's own iterator holds the receiver, whose drop disconnects its channel.
        if holds_receiver(&std_path(tcx, adt.did()))
            && let Some(message) = args.types().next()
        {
            owned.push(Type::Std(
                StdType::Receiver,
                Tys::new(vec![self.resolve_type(message, span)]),
            ));
        }
        for argument in args.types() {
            if flattened == Some(argument) {
                continue;
            }
            self.owned_by_iterator_part(argument, span, owned);
        }
    }

    /// What an iterator owns of `argument`, one of its type arguments.
    fn owned_by_iterator_part(&self, argument: Ty<'tcx>, span: Span, owned: &mut Vec<Type>) {
        let tcx = self.tcx;
        match argument.kind() {
            TyKind::Adt(inner, _)
                if !self.is_user(inner.did())
                    && StdType::parse(&std_path(tcx, inner.did()))
                        .is_none_or(|std_type| std_type == StdType::Peekable) =>
            {
                self.owned_by_iterator(argument, span, owned);
            }
            _ if argument.needs_drop(tcx, self.typing_env()) => {
                owned.push(self.resolve_type(argument, span));
            }
            _ => {}
        }
    }

    /// `<iterable as IntoIterator>::IntoIter`: the iterator `iterable` is made into.
    pub(in crate::resolve) fn made_iterator(&self, iterable: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.tcx;
        let into_iterator = std_trait_def(tcx, StdTrait::IntoIterator)?;
        let made = tcx
            .associated_item_def_ids(into_iterator)
            .iter()
            .copied()
            .find(|item| {
                StdAssociatedType::parse(tcx.item_name(*item).as_str())
                    == Some(StdAssociatedType::IntoIter)
            })?;
        // An `impl Trait` in it is proved by the type it hides, which normalization never reveals
        // where analysis left it rigid.
        let projection = Ty::new_projection(tcx, IsRigid::No, made, [reveal_opaque(tcx, iterable)]);
        tcx.try_normalize_erasing_regions(self.typing_env(), Unnormalized::new_wip(projection))
            .ok()
    }

    /// `<borrowed as ToOwned>::Owned`: the type that owns a `borrowed`.
    fn owned_type(&self, borrowed: Ty<'tcx>, span: Span) -> Type {
        let tcx = self.tcx;
        let owned = std_trait_def(tcx, StdTrait::ToOwned).and_then(|to_owned| {
            tcx.associated_item_def_ids(to_owned)
                .iter()
                .copied()
                .find(|item| {
                    StdAssociatedType::parse(tcx.item_name(*item).as_str())
                        == Some(StdAssociatedType::Owned)
                })
        });
        let Some(owned) = owned else {
            self.error(span, "rydshift: `ToOwned` has no `Owned`");
            return Type::Never;
        };
        let projection =
            Ty::new_projection(tcx, IsRigid::No, owned, [reveal_opaque(tcx, borrowed)]);
        let normalized = tcx
            .try_normalize_erasing_regions(self.typing_env(), Unnormalized::new_wip(projection))
            .unwrap_or(projection);
        self.resolve_type(normalized, span)
    }
}
