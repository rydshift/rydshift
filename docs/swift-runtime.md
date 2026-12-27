# The Swift runtime

An `Owning` callable exposes drop glue for generic containers that hold its erased type. A value
of an associated type generic over parameters of its own, which generic code holds as `Any`, is
dropped, cloned, compared, hashed, converted and operated on by the glue and witnesses of
`lang/erased/`, `Erased<Trait>` of each `<Trait>Witness`, which open the impl's of the value's own
type and read each value back as the type the impl's takes, a place through `MutRef.recast`, and
the glue a requirement is handed through `RecastGlue`. A future of such a type is polled through
`ErasedFuture`, which recasts its place and polls the impl's (`lang/erased/ErasedFutures.swift`). The iterator traits are erased in
`ErasedIterators.swift`, which `pixi run generate:erased-iterators` writes from the requirements
of `IteratorWitness` and `IteratorProvidedWitness` as they are, and a gate fails while it is
stale, and in `ErasedIterables.swift`: each opens the impl's witness, whose items are the
bound's, through the protocol's primary associated type, and calls its own, a provided method the
impl writes included, and hands a requirement that asks a witness of the iterator itself the
impl's own of `Iterator` or a recasting witness that reads the impl's iterator as the erased one
(`ErasedRecasts.swift`). Where the bound leaves the items open, the erased witness's are the
`Any` that holds the impl's, and it opens the impl's witness read at them: `RecastItems`, which
the same generator writes (`tooling/cli/src/erased_forwards/`), an `Iterator` whose every
requirement calls the impl's, each item it gives cast to `Any` and each it is handed cast back, a
closure and an `Owning` called through one of the impl's items, made again as they are, an iterator
of the runtime's it gives crossed (`CrossedAdapters.swift`: a crossing of a vector's or a slice's
`Elements` writes each step and each element written through it into the iterator it crosses, so
an object made of a `&mut` of that iterator, whose place reads a crossing each time, steps the
caller's), and each witness the requirement is handed
read at the impl's: one of the items through the `Erased<Trait>` whose `erased` is the witness
handed (`HandedOrd`, `RecastClone`), `Try` and `IntoIterator` of the item alike, one of the
iterator itself the impl's own or read so (`RecastDoubleEndedItems`, `RecastExactSize`), and one
of what takes in items, `IntoIterator`, `FromIterator`, `Extend`, `Sum` and `Product`, taking in
the impl's items through a `RecastItems` the other way (`RecastWitnesses.swift`); the erased
`DoubleEndedIterator`, `Extend`, `FromIterator`, `Sum` and `Product` fall back to the same.
Where the two sides hold a value as types Swift's cast makes no value of one of the other,
`Vec<Any>` and `Vec<V>`, a witness handed as a metatype converts it through a `Recaster`
(`Recasters.swift`), a type whose `made` and `back` make a value of its `Held` one of its
`Target` and back: `SameRecaster`, `CastRecaster` of two types Swift casts each of the other,
`InverseRecaster` the other way, `ComposedRecaster` of one after another, and the recaster of an optional, an array, a vector, a deque, a
box, a result, a `Cow` (through `Cow.crossed`), a `&mut` (through `MutRef.crossed`) and a tuple
(a type pack), made around the recaster of what each holds. `LentSliceRecaster` makes the window
generic code holds as the `MutRef` of its run the `MutSlice` code naming its elements holds. Its `placed` and `placedBack` make a value in a place both sides
reach, which a `&mut` refers to: each vector, deque or box in it is made a view of the other
side's (`Vec.placed`, `VecDeque.placed`, `Box.placed`, `Placing.swift`), whose every change is
made that one's too, in place, however it ends, and which `crossed` and `placed` give back as that
one, so the place each side reaches is one as Rust's is however long its borrow lives; a `&mut`'s
recaster reads its place so. What a vector, a deque or a box holds is read and changed through
inlinable members, each change of which tests whether the object is a view as it ends: an object
that is none pays that test alone. That test is the least a change can pay while every change of
a view is the source's as it is made: a view is an object of the same class as any other, which
generated code changes as it changes any, and writing its changes back only where the two sides
meet would lose one wherever a crossing that should flush it is missed. In release, a vector's
`push` and `pop`, inlined, run faster than before views were placed, an element assigned and a
deque's own operations run within a few percent of then, and only a loop that does nothing but
write a box's value, which the test keeps from staying in a register, runs several times slower.
A view made again of what a change made back holds a view of
each object of the runtime's the change put in it, so one its holder puts in it and changes after
is the other side's too. A hash map, a tree map and the sets over them are views the same way
(`HashMapPlaced.swift`, `BTreeMapPlaced.swift`): each member that changes one, each place it lends
and each entry it makes tests whether it is a view as the change ends, and a view's change makes its
source's table or tree the view's, each key and value made back, then makes the view's values
again of the source's in its own table or nodes, so a place or an entry it lent reaches the same
pair; a view that takes another map's state gives its source hashers of that state. `RecastingWitnesses.swift`, which the same generator writes from
the witness protocols as they are (`recasting/`), each with what a protocol it refines declares,
in its own file or another, declares `Recasting<Trait>` beside each `<Trait>Witness` an erased
witness forwards: generic at the witness handed and at a recaster of each of its associated types,
and of the items of the impl of `Iterator` `DoubleEndedIterator`'s and `ExactSizeIterator`'s
name, whose associated types are what those make, each requirement calls the handed witness's, each value it is handed made back and each it
gives made, a place read out and written back as the call ends however it ends (`MutRef.lent`),
so what the handed witness changes in place is kept, or, handed to a requirement that gives what
may hold its borrow, `as_mut` and its kin, a view of it, what it gives made a value in the place, a witness of glue or of a trait it is handed whose clauses
name the associated types handed as the recasting one the other way (`RecastGlueThrough`), and
each witness of a supertrait the protocol names is the recasting witness of the handed one's.
`RecastingIterator`, which the generator writes in `RecastingIterators.swift` of
`IteratorWitness` and `IteratorProvidedWitness`, forwards every requirement of both, so an impl's
own of a provided method is called, and hands a witness of the iterator itself as the handed one,
and one of its `DoubleEndedIterator` or `ExactSizeIterator` as `RecastingDoubleEndedItems` or
`RecastingExactSizeItems` (`RecastingIterables.swift`), which read the one handed at the handed
witness's iterator and items; `RecastingIntoIterator`'s iterator is a `RecastingIterator`.
Layout
queries construct checked array layouts and return `Err(())` when their size exceeds Rust's
`isize::MAX` limit.
`Location` debug output names its source-coordinate field `column`, matching the pinned standard
library.

`RydshiftApple.Bridge` converts `Unicode.Scalar` and Swift `Character` at Apple binding
boundaries, rejecting a grapheme made of more than one scalar as no Rust `char`.

`RydshiftMirror` and `RydshiftApple`, the runtime generated Swift imports.

## `mirror/swift/`

`RydshiftMirror`, the runtime generated Swift imports, and `RydshiftApple`,
what a translation that calls Apple's frameworks stands on: the proofs (`Platform`,
`MainThread`, and `Available`, an availability token's), the bridges each conversion of a binding
crosses through, and what a closure the platform calls stands on (`Callbacks.swift`: `Boundary`,
where a panic ends the process as one leaving `main` does through the runtime's `Process.endWith`,
`Callback`, and `MainBound`, which a call hops to the main thread with), and a control's
action target in AppKit and UIKit (`Actions.swift`: `ActionTarget`) and a timer's
(`Timers.swift`: `TimerTarget`) and a notification center's observer (`Notifications.swift`:
`NotificationTarget`), a UIKit app's delegates (`Application.swift`: `runApplication`), and
views told apart by ids (`Keyed.swift`: `Keyed`, nil where two share one) and one of two
(`Either.swift`), and Rust's futures on the main actor (`Tasks.swift`: `awaiting`, the future of
what Swift awaits, which its first poll starts as a task and any thread may poll; `spawnLocal`, which polls one on the
main run loop; `completed`, which a task polls one in; and `Entries`, which the conformance
runner drives an async entry with, turning the main run loop between polls) and a view that runs
one while it is shown (`Tasked.swift`), and one of AppKit's or UIKit's hosted in SwiftUI's
content (`Hosted.swift`). A SwiftPM package
tested with Swift Testing (`pixi run test:mirror-swift`), one directory per `std` family as
`mirror/typescript` has them. `process/Process.swift` exposes the current process identity as
Rust's `u32`. Its text is UTF-8 bytes (`Str`); `String`, `Vec` and `Box` are
final classes (`RustString`, `Vec`, `Box`) that hold what they own alone, so a move shares the
object (and a type may hold itself through a box, which a Swift value cannot) and
a one-field tuple is `Tuple1`, whose standard witnesses include its field's `Default`;
a `&mut` of one is the object; `Memory.functionAddress` exposes the stable address word used by
a function-pointer-to-integer cast; `RawPointers` reads through a raw pointer, checked as rustc's
`CheckNull` is by `Panics.raiseNonUnwinding` (`lang/RawPointers.swift`), and gives a pointer its address
and its witnesses through the kind of its type: an object's own, an island's for a value it keeps,
and for a value Swift holds by value where its place lies, in storage reserved for its variable,
which a `MutRef` and a trait object's conformer keep (`lang/PointerKinds.swift`,
`lang/PlaceAddresses.swift`, `lang/PointerWitnesses.swift`, `island/IslandPlaced.swift`); what a box
or the buffer of a vector or a deque holds lies where it did once another takes it, as two change
places or one is made another (`boxed/Box.swift`, `vec/MovedBuffers.swift`), and
`RustAtomicPointer` is `AtomicPtr` of a kind, under a `Monitor` (`sync/atomic/`); `MutSlice` keeps a vector, array place, or boxed slice as its
storage, writing mutations of boxed elements back to that box. Its windows lend a `&mut [T; N]`
as a `MutRef` of their elements (`first_chunk_mut` and its kin, `as_mut_array`), and lend
`as_chunks_mut`'s arrays and `as_flattened_mut`'s elements as a `MutSlice` read and written
through the window (`slice/SliceArrays.swift`). `Rc<[T; N]>` made by `TryFrom<Rc<[T]>>` is a new
allocation of the array that shares the slice's counts, so either pointer type upgrades, counts
and drops the other's (`convert/ArrayConversions.swift`); a vector's `IndexMutObject`
witness returns a runtime-object element itself after checking the index, while
`IndexMutPosition` returns a mutable scalar place (`ops/Index.swift`); a box's `ContentsMut`
witness lends its scalar contents as a mutable place and `ContentsMutHeld` lends runtime-object
contents as the object itself (`borrow/DerefMut.swift`); a `String` keeps its
`RawVec<u8>` cap beside its bytes (`string/StringCapacity.swift`): `format!` sizes it by
`Arguments::estimated_capacity`, `to_string`
is the standard library's specialization at the value's type, which its `Display` witness gives
(`DisplayWitness._toString`, which a reference's and a `NonZero`'s witness do not override, as
`Unspecialized`), `replace`, `replacen`, a case mapping, a join and a lossy conversion follow
Rust's reservations and pushes, and a string made where nothing follows Rust's growth (a
formatted panic's payload, an island's) has an unknown cap, which reading fails. Checked UTF-8
construction validates as Rust does; its unsafe unchecked forms trust the caller's validity and
an owned one keeps the vector's capacity. A `Vec` keeps `RawVec`'s cap beside its elements and moves it as
each operation of Rust's does, by the layout of its elements (`VecGrowth`, `vec/Capacity.swift`),
which the code that makes it knows or is handed as a hash map's growth is, and which is unknown
only where nothing can hand it (a destructor's, an island's, a framework's array), where
reading the capacity fails, saying so; joining vectors, arrays or slices, including generic
parts reached through a `BorrowWitness`, drops every completed clone if a later clone panics;
the same arithmetic grows a deque's cap beside its ring and a
heap's vector, which `BinaryHeap` holds as Rust's does; a `collect`
takes the path Rust's `SpecFromIter` takes, a vector's own `IntoIter` kept and an
`InPlaceIterable` adapter of one gathered in its buffer (`Iter.inPlace`), and drops what it
gathered as a panic of the iterator's drop unwinds, as `Vec::from_iter` does; a `Splice` puts its
replacements in as its drop runs, filling the drained places, reserving what the replacements'
hint says is left as `move_tail` reserves it, then gathering the rest (`vec/Splice.swift`); a
`Boxed` iterator forwards only what Rust's `impl Iterator for Box<I>` forwards, `ByRef` what
`impl Iterator for &mut I` does, and `ObjectSafe` a trait object's vtable, the methods that do not
need `Self: Sized`; an iterator of the program's is a `Stepped` subclass over its witness, whose
located hooks (`nextImpl(at:)`, `forEachImpl(_:at:)` and their kin) hand an own method that tracks
its caller where the library calls it; each requirement of `FromIteratorWitness`, `SumWitness`,
`ProductWitness` and `ExtendWitness` takes where it is called, `at:`, the library's line where the
library calls it (`docs/panic-locations.md`); `ExtendWitness` requires `extendOne` and
`extendReserve`, Rust's defaults where an impl writes neither, a tuple's `TupleExtend` is
`default_extend` over `ExtendedField`s that each drop their part after a field before them
panics, a `Tuple1`'s `SingleExtend` and `SingleFromIterator` forward to its field's, and `ExtendCloned`,
`ExtendCopied` and `ExtendMapped` step references through Rust's adapters; mutable chunks are views that write through their source, with `chunks_exact_mut`
omitting its trailing short window; its iterators (`iter/`) are subclasses of `Iter`, each adapter
and source ported from the standard library of the pinned toolchain, which is what they are
held to: each overrides the methods of `Iterator` its Rust type overrides (`advance_by`,
`nth`, `fold`, `try_fold` and their kin) and forwards them as it does, so the program's
closures run on the items and in the order Rust's do, and says whether it is `TrustedLen` and
how it may be read by position (`Access`, Rust's `TrustedRandomAccess`), which choose the
paths Rust's `zip`, `eq` and `collect` take; a tuple clone witness whose fields have glue pairs
each field's clone witness with that glue, recording completed clones and dropping them last
first if a later clone panics (`lang/Tuples.swift`). Standard iterator clones preserve owned
values, borrowed positions, string-search state, and the peeks held by set operations. `Iter` keeps an optional exchanged iterator behind
its stable identity: `mem::replace`, `mem::swap`, and an escaping generic `&mut T` can move any
concrete iterator through erased `Iter<Item>` without a downcast, while the returned iterator
continues the old state through a proxy; a type's `Hash` is its `HashWitness`, handed the
witness of the hasher, a `HasherWitness` whose methods the program does not write are Rust's
defaults, so a hasher is asked what Rust's is; a `dyn Hasher` is `DynHasher`, whose calls dispatch
through the concrete witness it was made with; and `DefaultHasher` is Rust's SipHash-1-3,
including Rust's nested private-state `Debug`,
(`hash/`); a `HashMap` is hashbrown's table, ported byte for byte (`collections/hash-map/`),
made with closures of how its keys hash and compare, since only its construction is handed
their impls, so a map whose hasher a program sees iterates and grows as Rust's, and one of
`RandomState` hashes with SipHash-1-3 keyed as Rust's is, grows as Rust's, and keeps its entries in
the order they were inserted (`hash-map/InsertedTable.swift`), as an island's and a TypeScript
program's do, so a map that crosses an island is walked in one order on both sides; its `Default`, a witness and so a
type, is told the table's group and its entries' size as types (`hash-map/TableShape.swift`);
map and set lookups through `Borrow<Q>` are handed the borrow witness and `Q`'s hash, equality
or order witness, so all four keyed collections search with the query type as Rust does;
each method that drops what the map
holds is handed the `EntryDrops` of its keys and values, and its drain is a `TableDrain`, whose
drop drops what it still holds until one panics, leaving the table no buckets, as hashbrown's
`RawDrain` does; a `VecDeque` is a ring and orders its elements lexicographically from front to
back; a `LinkedList` is nodes linked both ways, which drops front to back and clones into the
nodes it has (`collections/linked-list/`). A deque's `make_contiguous` rewrites the ring front
to back and lends that storage as a `MutSlice`, so writes through the result remain writes to
the deque; its
sorts, selection, `BinaryHeap` and B-tree (`slice/sort/`, `collections/`) are ports of Rust's,
and slice binary search and partition point preserve Rust's probe sequence; slice `fill`
preserves `clone_from` overrides, its final move and replacement cleanup; mutable slice range
queries keep their storage and `clone_from_slice` updates it in place;
a heap's `PeekMut` setting the rest of the heap aside as it lends the greatest mutably, as
Rust's leaks it, and sifting the greatest down as it drops,
the layout a sort reads of a type built of parts generic code is handed composed of theirs as
rustc composes it (`slice/sort/layout/`, a port of `rustc_abi::layout`'s structs, tuples,
arrays and enums, held to rustc by `test:layouts-swift`); a concrete layout also carries the
integer and variants `mem::discriminant` reads when generic code asks for one,
held to the same oracles as `mirror/typescript`'s, the B-tree's drops made with the glue a
collection is made with (`EntryDrops`); its `Future` (`future/`) is an open base class whose
generated state-machine subclass overrides `step(_:)`; the base steps it once per poll, owns its
unstarted, started, ended and dropped stages, and hands the body the location the poll was handed
(`poll(_:at:)`, which a `#[track_caller]` body reads; the platform's executors poll with none,
`poll(_:)`), and poisons it once its body panics, as Rust's coroutine is,
and its `Poll`, `Waker`, `RawWaker`, `RawWakerVTable` and `Context` are Rust's (`task/`), a waker
data and a table of functions, the program's own or the runtime's for an `Arc`'s `WakeWitness`, a
closure or a function pointer, a `&mut Context` the object, which
an assignment through it changes in place (`replace(with:)`). A `LocalWaker` is a `Waker`, as it is
a waker's `RawWaker` in Rust, with a `Debug` of its own (`Waker.LocalDebug`), and an `Rc`'s
`LocalWake` makes one through the same `WakeWitness`. A context holds its local waker and the
data a `ContextBuilder` (`task/ContextBuilder.swift`) built it with, a `DynAny`; `ext(unit:)` gives
that data, or the `()` the driver hands the call where the context holds none; its `Rc` (`rc/`) is an object over
an allocation that counts its strong and weak references, and `Cell` and `RefCell` (`cell/`)
objects. A cell whose value is in an island reads and writes it there (`island/IslandCells.swift`), and
an allocation an island gave a `Weak` to has no value until one upgrades. A `PartialEqWitness` says whether Rust's `Eq` marker also holds, so an `Rc` in generic
code selects the same identity-first comparison specialization as Rust. `DebugWitness` carries
the trusted random-access iterator marker for the same reason, selecting the exact generic `Zip`
representation. A `RefCell`'s borrows are
counted by the guards it gives, `Ref` and `RefMut`, which read
and give back their borrow through closures, so a mapped one keeps the cell's, its counts
atomic, as `Arc` is the same pointer; its `Mutex` and `RwLock` (`sync/`) are objects a guard
holds until it drops, which another thread waits for, a lock taken again where the thread holds
it ending the process, as Rust's never returns there and has no location to panic at, and poisoned as Rust's are, by a write
guard given while no panic unwound that drops as one does (`Panics.panicking`, the thread's, true
inside the runtime's unwinding cleanup and the hook). A lock sliced from an array shares that
monitor, holder and poison state with the original lock; `TryLockError` exposes its case and its
poison payload to generated pattern matching; its threads (`thread/`) run over pthread,
each with the runtime's state of it (`ThreadState`: its `RustThread`, named and numbered as
Rust's, the main thread's id the first, and its `thread_local!` values and the destructors of
those with glue), joined through the
packet the thread hands its outcome to, whose holder that lets go of it last drops what the
thread gave, and a `ThreadScope` waits for its threads, then panics where one panicked with
nothing to join it; a panic carries Rust's payload (`PanicPayload`: the `&'static str` of a
literal message, which `PanicMessage` tells from one that interpolates, the `String` of a
formatted one, or a value), and runs the hook on its thread as it begins
(`thread/PanicHook.swift`: Rust's default writes the report naming the thread in a binary, and
the note on backtraces after the first panic), which a binary's `main` does not report again;
standard output is a reentrant lock around a `LineWriter` of a kibibyte over the raw stream,
made at its first write, and standard error one around the raw stream, each raw write one write
of the descriptor, as Rust's `Stdout` and `Stderr` are; their `write_fmt` writes each piece by
`write_all` and fails where the standard library's own instance does (`io/Io.swift`,
`io/Streams.swift`); its `BorrowedBuf` and `BorrowedCursor` keep what is filled, whether the
rest is initialized and the storage they lend, a slice of optionals where it was made of
`MaybeUninit`s, and `read_buf` reads through the reader's witness into the part not yet filled
(`io/BorrowedBuf.swift`); its `Duration` (`time/`) is
Rust's, its float seconds rounded on the float's bits and its `Debug` Rust's `fmt_decimal`, and
its `Instant` and `SystemTime` read the clocks Rust's do, as Rust's Unix `Timespec`; its
`DynDebug` keeps both the formatting closure and the drop glue of an erased value it owns, as
the other owning standard trait objects do. Runtime objects that can be written through an
escaping generic `&mut T` replace their contents while keeping the referenced Swift identity
stable. This includes futures, contexts, wakers, heap `PeekMut` guards, formatters and every
debug builder; a future uses the same old-state proxy scheme as an iterator so a generated
state-machine subclass remains erasable. Checked conversions from `char` to an integer use
`TryFromCharError`, including its distinct formatting and identity; checked `u32` to `char`
conversions keep `CharTryFromError` separate. Its `Formatter` writes to a sink as
Rust's does, including through a crate's `FmtWriteWitness`, so fills, signs and character
formatting call `write_char` while text calls `write_str`, its builders (`fmt/Builders.swift`)
too, and text is searched by a pattern as
Rust's `Pattern` searches it, a char, a set of chars, an owned or borrowed closure, or text each
a searcher of Rust's (`str/Pattern.swift`), which its splits and matches step (`str/Split.swift`),
each dropping as it drops a closure pattern it holds, and a float
as Rust's does (`num/float/`): the shortest digits from Swift's own, of two as near the one
further from zero, and every rounding on the float's exact decimal expansion
(`Decimal.swift`), written in the parts Rust's `flt2dec` renders, each by its own `write_str`
(`FormattedParts.swift`); its `char/UnicodeTables.swift` is generated beside
`mirror/typescript`'s (`pixi run generate:unicode`). Its `island/` calls an island linked into
the program: `Island.call`, `send` and `sendChanging` call an export through the C functions
of its crate key's support (`IslandEntries`), flush what waits on standard output first, and
throw a panic the island caught as the program's own; `Island.lendSlice` and its kin
(`IslandSlices.swift`) hand an export where a slice's elements are, a `MutSlice`'s those of what
holds them in a program of one thread and otherwise a copy written back under their lock;
`IslandCodecs` is the host's half of
`rydshift_island/src/wire/`, held to `corpus.txt` (`IslandWireTests`), and a formatter crosses
as its options (`Island.formatter`, `Island.formatted`). An error crosses as `docs/islands/errors.md`
says: the island reaches a payload of the program's through the C functions
`IslandHostErrors.swift` exports, `rydshift_error_*`, and the program one the island keeps through
`IslandErrorKept` (`IslandErrors.swift`), a `DynError` whose glue drops it there. A payload of a
type of the island's crate crosses as its value: generated code makes its `DynError` through
`IslandPayloads.made`, which keeps on the object how the type's island codec writes the value, and
the crate registers, by rustc's identity of the type, how to make the object of one read back
(`IslandPayloads.registered`) as its root namespace makes `_islandEntries`, the island's entries
every island call reads, which `rydshift_payload_known` answers the island by
(`IslandPayloads.swift`). A panic the
program raises while formatting for the island waits in `ThreadState.hostPanic` until the island
has returned (`Island.calling`, `Island.outcome`), and one on a thread the island spawned aborts.
A generic island function holds the program's values through `IslandProxies.swift`: generated
code makes the call's `Proxies`, a `ProxySlot` of each slot (a type parameter, or an associated type its bounds leave free) with the glue it drops
one by, and the program's implementation of each method they forward (`Island.proxyMethods`),
then hands each value by its entry (`Island.proxyOwned`, `proxyShared`, `proxyMutable`); the
island calls a method and lets go of a value through the C functions `rydshift_proxy_*`. What the
island lends a method to change is written back once the method ends, whether it returned or threw
(`Island.proxyLeaving`, `ThreadState.proxyLeft`), for the island to read before the answer. A panic
of the program's there is kept by a number the island unwinds with, its outcome is `.program`,
and `Island.outcome` throws the kept panic once the island has returned; on a thread the island
spawned the island unwinds that thread alone, as Rust's does.
`panic/AssertUnwindSafe.swift` holds the marked value and supplies the witnesses for its
formatting, default, dereference and future impls; its mutable projection writes the field back
through the wrapper's place. Its asserted-callable witnesses use `Owning`, generic at the
callable's arguments and result, so no typed-throwing function type is a generic argument. The
back end reads a non-owning callable through `Owning.function` and lends it through a proxy that
replaces the enclosing `Owning` when written. `Owning.function` is mutable because a write
through a box of a function pointer replaces that function without replacing its allocation, and
`Owning.address` holds that pointer's address beside it. A function pointer is `FnPointer`
(`lang/FnPointer.swift`), its function beside its address: `FnAddresses` gives one address to each
function at its type arguments, nonzero as Rust's are, and records the address of a pointer
generic code is lent the function of against what that code holds, which gives the same pointer
back. `FnPointerImpls` holds its comparisons, its hash and its `Debug` and `fmt::Pointer`, all of
that address. `lang/OwningPointers.swift` writes the `fmt::Pointer` of a `Box` and an `Rc`, by where
the value lies (`lying`).
`OsStr`, `OsString`, `Path` and `PathBuf` are the runtime's `Vec<UInt8>` of their bytes, a box of
one a `Box` of it, and a path's `Components` a port of Rust's state machine, as the TypeScript
runtime's is (`path/`). `CStr` and `CString` are the runtime's `Vec<UInt8>` of their bytes, the
nul last, a `CString`'s room exactly its bytes as its boxed slice's is, and the errors of making
one structs and an enum of the runtime's (`ffi/`). `CStr::bytes` is the class `CStrBytes`, which
points into the C string as Rust's pointer does, its `Debug` naming the target's `c_char`. `std::env` reads the process through libc as Rust's Unix library does:
`environ` in its order, `getenv`, `setenv` and `unsetenv`, `getcwd`, `chdir`,
`_NSGetExecutablePath` and `confstr` (`env/`). `std::fs` makes the calls Rust's Unix library
makes, in its order (`fs/`): a `File` is its descriptor, opened with the flags `OpenOptions`
builds and refuses as Rust's do, read, written and sought by `read`, `write` and `lseek`, locked
by `flock`, cloned by `F_DUPFD_CLOEXEC` and closed as it drops; `stat` is `stat` on Darwin and
`statx` on Linux, its birth time given where the system keeps one; a `ReadDir` is `readdir`
over a stream its entries hold open, as Rust's `Arc` does, each entry's metadata `fstatat` of
its name; `remove_dir_all` walks a tree by descriptor (`openat`, `unlinkat`), following no link;
`copy` clones then copies with `fcopyfile` on Darwin; `rename_noreplace` is `renamex_np` or
`renameat2`, and a hard link then an unlink where the system has neither. A `&mut` of
`OpenOptions`, `Permissions` or `DirBuilder` is a `MutRef` of the value, and `TryLockError`'s
`Error` witness is `ErrorImpl`, apart from its variant `Error`. An `io::ErrorKind` is its variant's
name, ordered and hashed by the discriminant its place in Rust's declaration gives it
(`io/ErrorKinds.swift`); an `FpCategory`, a `Delimiter` and a `Spacing` are their variants' names,
written by `NamedVariant.Debug`.

`std::process` runs a child as Rust's Unix library does (`process/`). A `Command` is the final
class `ProcessCommand`, a `&mut` of one a `MutRef` of it, holding its arguments as C strings (one
holding a NUL replaced by `<string-with-nul>` and noted, so the spawn fails with `InvalidInput`)
and its environment changes sorted by their bytes, as `CommandEnv` keeps them, with whether it set
or removed `PATH`. A child is started by `posix_spawn`, its streams duplicated onto its own, its
signal mask emptied and `SIGPIPE` set back to its default; a bare program is found by
`posix_spawnp` on the parent's `PATH`, and once the command set or removed `PATH`, where Rust forks
to run `execvp`, on the child's, each entry tried in turn as `execvp` tries it. On Darwin a relative
program with a directory to change to is started from there, as Rust's `execvp` starts it. `status`
inherits each stream it was not told of; `output` gives standard input `/dev/null`, polls both
pipes to their end and then waits, its vectors grown as `read_to_end` grows one reading all of a
pipe at once. `ExitStatus` is `ProcessExitStatus`, the raw wait status read by each system's
macros and shown with the target's table of signal names, `Stdio` the enum `ProcessStdio`, which
owns the descriptor of the file or the child's pipe it was made of, and `Output` the struct
`ProcessOutput`. `spawn` gives a `ProcessChild`, a struct of the program's ends of the child's pipes
and its process, whose status `waitpid` gives once and the process keeps. A stream's descriptor
below 3 is duplicated before the child starts, as Rust duplicates it, since another of the child's
streams may take its place first.

A command that sets what `posix_spawn` cannot (a user, a group, supplementary groups, a root
directory, a closure of `pre_exec`, or `setsid` off glibc) is started by a fork, as Rust's
`do_exec` starts it (`process/ProcessFork.swift`): every C string is built before the fork, and the
child, allocating nothing, takes its streams, its groups, group and user, its root and directory,
its process group and session, sets `SIGPIPE` back, runs each closure and calls `execvp` with the
command's environment, writing the errno that stopped it to a pipe closed on `exec`, as Rust's
child writes it. A closure that panics in the child aborts it. `exec` runs the same steps in the
program's own process. `ChildExt`'s signals are `kill` and `killpg`, which give `Ok` once the child
was waited for. `get_args` and `get_envs` are `ProcessCommandArgs` and `ProcessCommandEnvs`, shown
as Rust's `CommandArgs` and `CommandEnvs` are.

`std::os::fd`'s descriptors are each a struct holding its number (`fs/Descriptors.swift`,
`process/ProcessDescriptors.swift`): `File`, `OwnedFd`, `BorrowedFd`, `PipeReader`, `PipeWriter`
and the program's ends of a child's streams conform to `DescriptorHolder`, so a conversion between
two of them is `Target(fd: source.fd)`, which `Descriptors.Converted` and `ProcessStdio.FromHeld`
are. `AsFd`, `AsRawFd`, `FromRawFd`, `IntoRawFd` and `IsTerminal` are witnesses of each holder, of
the standard streams and their locks, of `RawFd` itself and of what points at one; their objects
are `DynAsFd`, `DynAsRawFd` and `DynIsTerminal`. `from_raw_fd` and `borrow_raw` refuse -1 where
their caller called them, as Rust's `expect` does.

`proc_macro` is reached without its bridge, as a translated program is never a procedural macro
(`proc_macro/`): a `TokenStream` is the empty struct, written as `TokenStream []` and as nothing,
its trees an `Iter<Never>`; `expand_expr` gives the `ExpandError`; `FromIterator` and `Extend` of
trees or streams ask the iterator's hint at their own sites, refuse a lower bound no buffer of
20-byte trees or 4-byte handles holds, and step it. Every other type is `Never`, and its
constructors panic as the bridge's absence makes them.

## `mirror/swift-aborting/`

The runtime of a program that aborts on a panic: `mirror/swift`'s modules, of the same names, so
that a program links one or the other and generated code names nothing differently, as Rust's
panic strategy is the final binary's. Under abort a panic ends the process where it begins
(`Panics.raise`), so nothing throws but a future's cancellation, and a call pays for no error it
cannot throw. `pixi run generate:aborting` writes it with `tooling/aborting`, a SwiftSyntax
rewriter: it takes `throws(Panic)` out of every declaration, accessor, closure and function type
but what takes a `Resumption` and `Resumption`'s own members, then type-checks each module for
macOS and iOS and settles what the compiler says by its diagnostics' names, until it says
nothing. A `try` covering nothing goes, a `catch` that cannot be reached goes and leaves its `do`,
and a `throw` nothing reaches ends the process naming what it threw. A `try` of what still throws,
in a function that no longer does, ends the process the same way: a poll never cancels the future
it polls, and `Result.get` still throws the panic it holds. What was written adds no Swift lint
violation the source does not already have. A `try` or a `throw` in an `#if` clause neither
platform compiles is refused. The tests are the
runtime's but each that observes a panic, by catching one, expecting a throw or an exit, or
panicking on purpose, itself or through what it names (`pixi run test:mirror-swift-aborting`).
The sources are checked in. The runtime and its tests are each written on their own, and only
where stale: `runtime.hash` and `tests.hash` record the code, comments and blank lines aside, of
what each was written from, as it was when the rewriter began, and of what was written
(`tooling/cli/src/swift_source.rs`), so a source edited while it runs leaves it stale, and
`tooling/cli/tests/aborting.rs` fails where either is stale.
