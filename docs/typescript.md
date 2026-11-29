# The TypeScript back end

Layout queries include checked array layout construction, retaining `Layout::array`'s `Result`
and exact byte counts past JavaScript's safe integer range.

The back end, its runtime `@rydshift/mirror`, and the kernels it calls.

## `rydshift_typescript/`

The TypeScript back end, and its plugin, `rydshift-typescript`
(`main.rs`). The only code that touches oxc or knows what `@rydshift/mirror` exports
(`runtime/`). `island/wasm.rs` reads what a built
WebAssembly island declares, and `island/check.rs` checks it. `calls/` generates std calls
by family, `drops/` drop glue and live flags, `js/` the oxc AST builders, `host/` the
platform's operations and the conversions around them (`callback.rs`: a closure the
platform calls). `conformance/` answers the conformance runner (`rydshift-typescript
conformance <command>`): how its output is laid out and named, which strategies a suite is
built with again, the runtime's build, the type-check, a run of an entry under Deno through
`conformance/driver.ts`, and whether a build with islands generated the same files.
Temporary holders are attached to rustc's temporary scopes, block remainders, or the body
that owns an otherwise outermost holder. Their generated `try`/`finally` blocks drop in reverse
construction order. An earlier call operand that must wait while a later operand constructs a
longer-lived temporary is dropped first if that later operand unwinds, before the temporary's
own scope drops it. Standard-library operations that can
discard an owned value are handed its generated glue; a replacement holds the new value once
the old value's destructor has run, or panicked. A closure that owns a value with a destructor,
handed by value to a standard function that keeps no hold of it (it is in neither the output
nor another argument, nor handed to a thread or the panic hook), is dropped once the call
returns or as it panics (`format/released.rs`); a function that calls it once by value drops it
as that call ends in the runtime, as `cmp::max_by` and `Ordering::then_with` do.
The standard `Deref` and `DerefMut` records for a mutable reference preserve its reference
object when the pointee is value-like: `Deref` reads it, while `DerefMut` lends it. For an object
pointee, both use the object directly (`calls/places.rs`). A callable type parameter is
value-like here: `&mut F` remains a reference object so assigning through it replaces the
callable in its Rust place, and calling through it reads the current callable from that object.
Standard `Index` and `IndexMut` records similarly preserve mutable range views for sequences and
UTF-8 text, including writes through a generic `&mut str` range and in-place ASCII case
conversion. A `String` held as an object lends that range through a text reference which
replaces the object's fields in place. Map records carry the selected
borrowed-key hashing, equality, and ordering records.
A `SliceIndex` record, built where the index's type is known, has `get`, `getMut`, `index` and
`indexMut` members, each of which makes the call that index would make if written out. Generic
code indexes a slice, a vector or text by a type parameter through that record: `get` and
`get_mut`, `Index` and `IndexMut`, and the `Index` records it hands on
(`calls/records/slice_index.rs`).
When string capacities are observable, a tree range borrowed as `str` converts both bounds to
the stored `RustString` form and compares them with the stored key's records.
Generated drop glue for an ADT reads stored generic layouts and bound records through distinct
symbols. It takes const arguments as values alongside the value being dropped and hands them to
the `Drop` impl before bound records and type-parameter glue, so two
instantiations such as `Buffer<3>` and `Buffer<64>` run their destructor with distinct constants.
`Pin<Box<T>>` is held as the boxed value. Its mutable projection is emitted as a reference
with a getter and setter for a value-like pointee, so assigning through `Pin::as_mut` writes the
original local; an object pointee, including a trait object, is projected directly in place.
An escaping mutable reference is either a `Ref<T>` place or an object kept in place. Generic
`mem::replace` and `mem::swap` distinguish those at runtime; object replacement transfers own
property descriptors to a fresh old value and installs the replacement's descriptors on the
stable object, so erased iterators, futures, formatters, builders, guards and task objects need
no type-specific downcast. An object returned through a generic mutable reference remains that
object when handed to these operations, including an object such as `PeekMut` that also acts as
a reference to what it guards.
An associated type fixed to a slice is resolved before that representation choice, so its
mutable reference is an array-or-slice view instead of a reference to an owned array.
`Option::as_deref` dispatches custom and generic payloads through their selected `Deref`
record. Standard erased wrappers, including `Pin` and `ManuallyDrop`, keep the represented
value, while a non-text `Cow` maps its present variant through `Cow.deref`; an `Rc` or an
`Arc` maps to the value it shares, and an option of a reference to a pointer to that pointer.
A call of a function of the crate writes out its type arguments, those of the associated types
the callee declares a type parameter for among them, each as the call's argument and result
types show it (`expressions/calls/type_arguments.rs`); a call that cannot show one leaves them
all to inference. An impl's record resolves what the impls of its trait's bounds fix their
associated types at from their proofs, and the standard records of `Deref`, `Index` and
`BuildHasherDefault` carry the glue of the associated type they fix. A record's member of a
bound of an associated type generic over parameters of its own, that declares bounds of them, is
a function of their records, which a use hands from its proof (`calls/records/own.rs`).
Slice joining and concatenation similarly dispatch generic parts through their selected
`Borrow<str>` or `Borrow<[T]>` record before calling the text or vector runtime operation.
`AsRef<[T]>` of a vector's `IntoIter` and `Drain` and of a slice's `Iter` and `IterMut`, each an
`ArrayIter`, is the elements it has left (`iter/viewed.ts`). The impl of every type by its `Into`,
`TryFrom` and the `TryInto` that stands on it, is `Ok` of that `into`, as a record and as a direct
call of a value no cast converts (`calls/records/conversions.rs`).
Joining slices distinguishes a single-element separator from a slice separator, whose elements
are cloned into the result in order.
`ControlFlow` uses the runtime `Result` shape, with `Continue` as success and `Break` as
failure, including its variant-specific drop behavior and `?` branching.
Web bindings represent a Rust `char` as a JavaScript string and validate that a platform result
contains exactly one Unicode scalar.
`std::hint::spin_loop` emits no JavaScript operation, matching the hint's lack of semantic
effect while leaving scheduling to the JavaScript host.
Patterns of tagged standard enums, including both variants of `TryLockError`, compare the
runtime object's `tag` and read its numeric payload where the variant holds one.
A mutable reference to a function value uses the runtime reference object, so replacing a
function pointer writes the caller's place. Function-pointer equality and `ptr::fn_addr_eq`
compare the stable synthetic addresses used by pointer-to-integer casts, and so does generic
code's `PartialEq` of one (`Mem.FunctionPartialEq`). Shared function references remain the function
value itself. When a callable reference is handed through another callable bound, the call reads
the referenced function and instantiates the receiving bound with that function's signature,
while keeping the original place borrowed rather than transferring its drop glue.
Borrowed hash and tree set operators dispatch through their standard trait records and return
owned sets, matching the corresponding lazy set operation followed by cloning and collection.
The records of `Pin` clone and format its pointer, while comparison and hashing use
that pointer's selected `Deref` record, and its default is the pointer's. Array default records
carry the fixed length and drop partially made values if an element's default throws; `[T; 0]`
and a box of a `str` or a slice, whose impls ask no default of what they hold, are empty. A
mutable slice or string likewise defaults to its empty view. Slice iterators, mutable slice
iterators, vector owning iterators and `Empty` use one record that makes an empty `ArrayIter`.
A record of `Extend` hands the collection the iterator its bound makes; `()`'s takes each item by
a `for_each` and keeps none. Its `extendReserve` is the collection's own where Rust's writes one (a
vector's, a deque's and a heap's `reserve`, the hash tables' half of it once they hold entries, a
string's of characters), and the runtime's `extendOne` and `extendReserve` (`iter/extended.ts`)
call the record's or Rust's defaults: `extend` of the one item, and nothing. A call of either,
on any type, is a call of its impl's record. Text records accept boxed and borrowed-or-owned text,
and extend the string's place as it grows; tuple records are Rust's `default_extend`: each field
reserves for the hint, then a `for_each` hands each field its part by its `extend_one`, a panic
dropping the parts after it. An `extend` of a standard collection by references to what it holds
wraps the iterator in the adapter Rust's impl steps it through (`referenced_items`), cloning by
the `Clone` the driver nests in the impl's proof. Formatting arguments and panic locations expose their standard copy, clone and
formatting records; a waker its clone, which shares its data, and its `Debug`, which writes the
addresses of its data and vtable as `fmt::Pointer` does (`fmt/pointer.ts`, `lang/address.ts`),
and a context its `Debug`.

## `mirror/typescript/`

`@rydshift/mirror`, the runtime the generated code
imports. Published on npm; `pixi run build:mirror` builds its `dist/`. Its float
functions (`src/num/libm/`) are a port of Rust's `libm`, the toolchain's own
(`tooling/oracles/libm`), which `pixi run test:float` holds it to; nothing in it is itself WebAssembly. Its sources are one directory per family, named for the family's path in
`std` (`option/`, `cmp/`, `fmt/`, `cell/`, `sync/`, `collections/hash-map/`,
`num/integer/`); `lang/` holds what the language itself needs and no library module does
(references, trait objects, tuples, closures, the trait record types, panics). A family's
directory holds its implementation, a `namespaces/<name>.ts` for each namespace generated
code reaches, and an `index.ts` that is the family's face: it exports each namespace with
`export * as`, beside the type that shares its name where there is one, and the package
index exports from the family indexes only. A new item goes in the directory of its `std`
path, never in a catch-all. A namespace (`Vec`, `Option`, `I32`) is a module of functions,
so a bundler keeps only what a program calls. A runtime type
(`HashMap`, `Rc`, `Formatter`) is a class of fields only; what it does is functions of the
namespace with its name, each taking the value first (`HashMap.insert(map, key, value)`).
Slice algorithms are functions of `Vec`; `partitionPoint` uses Rust's binary-search probe
sequence, including the final repeated probe.
Read-only byte consumers, including UTF-8 validation and lossy decoding, accept arrays and
mutable slice views and traverse a view without first copying it.
`RcValue<T>` keeps generic `Rc<T>` accurate when a `T: ?Sized` parameter is instantiated with a
trait object, whose vtable travels beside the shared pointer rather than inside it. An implicit
`T: Sized` parameter remains the ordinary `Rc<T>` representation.
An iterator object inside a `RefCell` keeps that vtable through a borrow; its iterator records
read the guarded iterator through the resulting guard, whose lifetime continues to control the
cell's borrow flag.
Borrowed map and set queries use dedicated runtime functions carrying `Borrow<K, Q>` and the
query's own `Hash` and equality or order records; hash tables hash `Q`, not the stored `K`.
The `Process` namespace reads the current Deno or Node process identity and uses the single
page identity where no host process exists.
`PartialEq` records also carry whether Rust's `Eq` marker holds, which lets generic `Rc`
comparison select Rust's identity-first specialization.
Only the two iterator `Debug` records handed to a generic `Zip` carry its trusted random-access
marker; ordinary formatting records keep their original shape. `ToOwned` records carry the associated `Owned: Borrow<Self>` record used by generated generic
code, beside the owned value's drop glue.
An iterator is the same (`Iter.map(iterator, f)`), so generated code wraps calls where Rust
chains them; the iterator class keeps only what an adapter overrides (`next`, `nextBack`,
`sizeHint`, `len`, `drop`). Each function gives the exact class it makes (`Iter.map` a
`MapIter`), and the back end types an iterator as the class of its Rust type
(`types/iterators.rs`). A `scan` keeps its state in a runtime cell, but hands the mapping closure
the object itself for an object-held state and the cell reference for a value-held state, matching
the representation of Rust's `&mut State` in either case.
An impl of the program's that writes its own of a provided method of `Iterator`,
`DoubleEndedIterator` or `ExactSizeIterator` is called wherever Rust calls it. The runtime's
iterators reach an impl's own `size_hint`, `count`, `last`, `nth`, `advance_by`, the folds, `len`
and the consumers of one closure through the record they step it by, their defaults running
through those of the others as Rust's do, each handing the fold it reaches where the standard
library calls it (`count`'s `fold`, `advance_by`'s `try_fold`, `rfind`'s `try_rfold`), which an
own fold that tracks its caller reports. Any other, called through a bound, is the impl's own
where the bound's record has it, its record following the trait's declaration of the method
(`Function::declared`): the call hands it what the trait declares the method to take
(`ProvidedCall`), and where the impl writes none of it, its own of what the default reaches, as
the default reaches it, `ne` its `eq` or `eq_by`, `lt` and its kin their `partial_cmp` or
`partial_cmp_by`, `cmp` its `cmp_by`, `is_sorted` its `is_sorted_by`, and the `_by_key` methods its
`map` (`expressions/provided/`), handed the location in the standard library where the default
calls it (`ProvidedMethod::reached_at`), which one that tracks its caller reports, as an own
`advance_by` that tracks its caller is where `nth`'s default calls it.
Range constructors explicitly name their element type, so a hybrid pointer-sized endpoint does
not narrow the range expression to the representation of one endpoint.
Array and vector `IntoIterator` calls likewise name their Rust element type, including an empty
array whose JavaScript literal alone would infer `never`.
Immutable exact-chunk iterators expose the shared-slice representation their Rust item type
names, while the runtime may populate that iterator with array snapshots.
An iterator whose pointer-sized item field crosses from the number-counted runtime is named and
cloned as the mapping adapter that performs that crossing.
Clone records carry an overridden `clone_from` when an impl supplies one; generic calls dispatch
to it and otherwise retain the default clone-then-replace behavior.
Owned deque iteration is selected from the resolved iterator result, and the iterator receives
the element glue needed to drop values it has not yielded.
An iterator trait object remains a `Dyn` pair, including its concrete layout and vtable, and is
adapted to the runtime iterator only while an iterator operation steps it. Runtime wrappers
around any trait object, including `Weak`, keep that same pair outside the wrapper. A struct
whose last field holds a trait object is the data of such a pair; its destructor, generic over
that field, is handed a view of the struct whose sized fields read and write the data and whose
last field is the pair of what it holds (`drops/glue/adts.rs`).
A standard iterator whose items cross out of the runtime is held as a mapping of the runtime's
own, and its `Debug` writes the iterator it maps (`IterDebug.crossed`, `types/iterators.rs`). A program iterator record is adapted from the program's `usize`
representation to the runtime's number counts, including exact-mode records whose counts may
be numbers or bigints. Standard iterator impls for mutable references forward the nested
iterator record one reference at a time; this preserves generic witnesses and lets a referenced
box reach the box adapter instead of being mistaken for a concrete runtime iterator. Exact-mode
pointer integers likewise narrow only when they enter a
number-counted runtime operation; a bigint beyond its exact counting range is refused. A record
of `Clone` of an iterator or a closure is a function of
its namespace (`iter/clone.ts`: `Iter.cloneMap(source, mapper)`; `Closure.cloneRemade`),
handed the records the Rust type's `Clone` impl asks for, in its order
(`StdIterator::clone_parts`); a record of `Copy` of a closure or a function is its record of
`Clone`. A crate iterator's `fold` takes the record's ordinary two-argument
folder. Its body calls that folder without the caller-location parameters used by unconstrained
generic callables, so the record satisfies the runtime iterator witness and Rust's defaults
dispatch through it. Its nightly `try_fold` and `try_for_each` are other record members, with the
result parameter represented as `ControlFlow<Stop, Accumulated>` (of nothing for `try_for_each`)
and `Try::from_output` as `proceed`; the runtime's short-circuiting defaults and its
`tryForEachOption` and `tryForEachResult` call them when the impl supplies them. A call of
`try_fold`, `try_rfold` or `try_for_each` whose closure gives a `ControlFlow` is the `Result` form
of it, as a `ControlFlow` is held as a `Result`, `Continue` first; so are `try_find` and
`try_reduce` (`iter/try-consumers.ts`), and the driver makes `try_collect` the `collect` of an
`Option` or a `Result` through `&mut self`, as the standard library's is. Generic code bounded by
`Try`, `FromResidual` or `Residual` is handed their records (`result/try-records.ts`): `fromOutput`,
`branch` (the `ControlFlow` held as a `Result`) and `fromResidual`, and a `Residual`'s the record of
the `Try` its family goes on with. In a short-circuiting fold an impl writes its own of (`try_fold`,
`try_for_each`, `try_find`, `try_reduce`, `try_rfold`), `?` on the fold's result,
`Try::from_output`, `branch` and `from_residual` are the runtime's `ControlFlow` instead. A record of `Debug` of an iterator is likewise a function of
`IterDebug` (`iter/debug.ts`), handed the records of what the iterator holds, its source or its
items, and writes the state Rust's type keeps (`format/iterator_debug.rs`). A function that consumes an `impl IntoIterator` (an `extend`, a
formatter's `entries`) takes it through `consume` (`iter/consume.ts`), which drops an iterator
once it ends. `FromIterator` reuses the vector and string collectors for boxed slices, boxed
text and cows of slices; tuple collection defaults each field and extends it through its own
record (`iter/consumers.ts`). Collection `IntoIterator` calls distinguish ownership from shared and mutable
borrows, so a mutable map uses `iterMut` and an owned map still gives up its entries. A
synthesized record carries item drop glue both on its nested iterator witness and on its outer
associated `Item`, so generic consumers drop replaced items at their Rust point. No
namespace exports a function named `then`: a module with
one is a promise to whatever awaits it. The numeric
modules (`src/num/integer/namespaces/i8.ts` to `usize.ts`, `src/num/float/namespaces/f32.ts`
and `f64.ts`) are generated: `pixi run generate:numeric` writes
them from `src/num/integer/` and `src/num/float/`, so change those and regenerate.
JavaScript exposes no function code address, so `Mem.functionAddress` assigns each function
object a stable nonzero pointer-sized identity; a function-pointer-to-integer cast then uses the
same integer truncation as every other cast.
`src/char/unicode.ts` is generated too: `pixi run generate:unicode` asks Rust's standard
library about every code point and writes what each runtime classifies and maps characters by,
so a program reads text as the Rust it was translated from does, whatever Unicode the
JavaScript running it knows. No function of the runtime asks JavaScript's built-in Unicode
tables.
`island/` is not a family of `std`: it hosts an island. `Island.load` reads the island
from the address of its file, `Island.instantiate` gives it a
WASI host (`wasi.ts`) in place of an operating system and `Island.call` calls one of its
exports, throwing a panic that unwound inside it as the `RustPanic` it is. An island's memory is
addressed by 64 bits, so every place and size it hands the host or takes from it is a bigint,
read as a number while it is safe (`memory.ts`), and a size the host writes back is 8 bytes. A
value that is one value of the machine crosses as itself through the codec of its type
(`codec.ts`: `Island.u32.lower`, `Island.u32.lift`); a `usize` or an `isize` crosses as the
64-bit integer it is, held as the program holds pointer-sized integers (`Island.usize`, or
`u64` and `u64Number` under the other holdings). Anything more crosses as bytes (`wire.ts`): the
arguments are written into what `Island.begin` gives, `Island.send` calls the export and
gives its answer to read, and each value is written and read by the `encode` and `decode`
of its codec (`Island.text`, `Island.vec(Island.u8)`, `Island.option(...)`); a tuple, a
struct or an enum has its codec written out in place by the back end, over the codecs of
its parts. A slice codec encodes either an array or a mutable slice view and decodes an owned
array; `Option` and `Result` preserve that distinction for nested slices. Only the `write*`
functions of `wire.ts` touch a writer's buffer, since making
room may replace it. What
the host provides is listed twice, here and as `WasiFunction` in the back end's
`runtime/island.rs`, which is what a built island's imports are checked against
(`island/check.rs`): add to both. The host writes
what the island writes through the io module, behind whatever of a line the program has
waiting, so the two keep their order. A host import never throws, since Rust code is on
the stack: it answers with a WASI error number. `proc_exit` is the one that cannot return,
so `std::process::exit` inside an island is exact where there is a process to end and not
in a browser, where it unwinds through the island. An island compiled for threads imports
its memory: `Island.load` makes it shared and addressed by 64 bits, as large as the import
section asks (`memory.ts`), and refuses one addressed by 32, and every thread is a worker of the runtime's (`thread.ts`) over the same
module and memory, started by the spawner (`spawner.ts`), a worker that never waits, which
each thread asks through a port (`threads.ts`). Only the program's side starts the spawner
(`spawning.ts`), so no worker module imports one that starts it: a bundler refuses workers
that start each other. Every read of a shared memory asks for a view
as large as it reads (`memory.ts`'s `buffer`), since another thread may have grown it. The
design, and where a thread may wait, is `docs/multithreading.md`. A `thread_local!` of
translated code is a `LocalKey` (`thread/local.ts`) handed its value's glue where it has any,
a `const { .. }` one's value made for a `set` to replace and drop rather than stand in for:
its value is dropped as the main thread ends (`process/main-thread-end.ts`, once `main` returns
or panics), the last made first, and the key gives no value from then on, as Rust's; an
island's main thread ends then too. A panic that ends the main thread has its payload dropped
first, as Rust's runtime drops it, and aborts the process where that drop panics.
`browser/` is not a family of `std` either: it stands between Rust and the platform.
`host.js` is the platform's global object, typed by the generated `globals.ts` (written by
`tooling/browser/`, so nothing depends on TypeScript's `lib.dom`). `Browser.attempt` turns
an exception a binding may throw into its `Result`, and any other into a panic;
`Browser.callback` makes a function the platform calls from a Rust closure, each call an
entry into the program (`boundary.ts`: a panic there ends the program as `main` ends it);
the synthetic callback operation evaluates that function and unit output conversion then yields
`undefined`, matching the Rust binding's return;
`Browser.promise` is a future over a promise, `Browser.spawnLocal` polls a future on the
event loop, `Browser.detect*` detect features, and `Browser.gated` reaches a member an engine
may lack, which generated code reaches only with its feature's token.
Feature tokens have no JavaScript value. A host call omits a direct token and omits token
members from dictionaries, while a host result or callback argument reconstructs the Rust
proof with each of its unit fields.
A function nested in a host result is wrapped as a Rust closure, converting each later call's
arguments toward JavaScript and its result back toward Rust.
Recursive web values use a named module-local type for their platform shape and named conversion
functions in each direction, so a callback can receive a finite dictionary whose next member is
another dictionary of the same kind.
Host calls recursively flatten directly nested argument structs after evaluating their outer
operand once. An inbound union makes every member's test in WebIDL's order, whichever variant it is of
(`host/structures.rs`), with dictionary and record members as the object case after interface,
buffer, callable and iterable members.
A web worker entry is exported even when it is private in Rust. Each place a function, or
`mem::drop`, becomes a value of the type a worker is spawned with generates the function's worker
module beside its own module and registers it for the value (`Browser.workerEntry`, by the
function's identity in a `WeakMap`), so a value from anywhere, a parameter, a field or another
crate, spawns the worker it was registered with and every module stays visible to a bundler.
Worker codecs instantiate the fields of generic structs and enums at the message type's concrete
arguments before composing their field codecs (`island/wire.rs`, a `Crossing::Message`); the
standard library's types only a message carries are `island/standard_wire.rs`'s, written by the
runtime's `island/messages.ts`, a hash map's table by `collections/hash-map/store/copy.ts`. An
iterator crosses as what it has left and each adapter's state around it, made again as the runtime
class it was (`island/iterator-messages/`). A standard iterator's type names the iterators it
adapts and the functions it calls (`StdIterator::held_arguments`), so the codec is composed from
the type: what the runtime steps through as its own stepped iterators (a take, a skip, a step, a
reverse, a fuse, a cycle, a peek, a box) hands on its items' codec, and the first part past those
is the one adapter of that codec, whose sources have codecs of their own (`island/stepped_sources.rs`):
an adapter that calls a function (map, filter, scan, flat map and the rest) crosses with the
function by its codec, a chain by a codec per half, an iterator of the program's by its value's
codec and its record, one generic code is handed by the codec it is handed, and set operations,
escapes, UTF-16 and UTF-8 iterators, a path's and the environment's iterators, a reader's
iterators and a slice's runs by codecs of their own. A `Cycle` starts again by a clone composed
from its decoded source, each collection's iterator in it cloning its elements at the site the
clone that made it did. What drains, borrows mutably or holds a directory stream is a place, no
message's. A function crosses by the key its module registered it under, a closure by its
place's key and what it captured: a closure a message's type or a codec handed to generic code
names, or that an `impl Trait` hides, is made by a function of its module's of its captures,
registered under the key with their codec, and each closure that function makes is marked with
both (`expressions/closures/crossing.rs`, `island/registered.ts`). A function of type
parameters, a constructor and a trait's method made values in code of none are the module's
constants, registered under their place's key. Each crate writes a module that loads every module
of its own that registers something and the same module of each crate it links, which a worker
loads (`host/functions.rs`). A closure or a function value written in generic code is registered
for each instance of the code the crate makes, under the place's key and the instance's key, the
identities of the layouts the instance's type parameters have (`Island.instanceValue`,
`host/registrations.rs`); the driver lists the instances before layouts settle
(`resolve/crossing_closures.rs`). A generic function of a library registers a maker of its values
at any instance, and each crate that links it registers those of the instances it makes
(`Island.registerMadeClosure`, `Island.registerMadeValues`), matched by the closure's item path,
which every build of the crate gives it. A value of the program's that implements a function
trait, handed to generic code that takes it as a function or given back by it, is turned in
place wherever it is held: a field, a shared slot (`Rc`, `Arc`, a cell, a lock, a once or lazy
cell), each collection, a map's entry, an iterator's items, an enum's variant, a `Result`'s
parts, a range's ends, and what an io adapter holds: the reader of a `Cursor`, `Take`, `Chain` or
`BufReader`, each of which reaches it through the bound the call hands, and the writer or reader
of a `BufWriter`, `LineWriter`, `IntoInnerError`, `Bytes`, `Lines` or `Split`, which keeps the
value while the function made of it stands in its place, so what it writes or reads through
still reaches the value (`expressions/program_callables/`, `lang/closure.ts`,
`io/held-values.ts`). Generic code calls it through a
record that also answers the value's other traits (`Closure.heldRecord`), and so does a call of
a method of a trait object generic code made of such a value, whose own bounds' records read the
value the function made of it holds. What a standard trait's
method of the program's impl takes as its own type parameters crosses by the codecs a call of the
program's names, `fold`'s and `try_fold`'s; any other call, the runtime's own among them, names
none, and the method holds handles in their place (`Island.foldCodec`, `HANDLED`), as code generic
over a type with no bound can only hold such a value, drop it or send it on. A layout composed of
a type parameter's projection and an impl's own parameter is tabled with its codec, which a
message reads by the template and its atoms' layouts (`Island.setTabledCodecs`,
`Island.tabledCodec`, `resolve/layouts/codecs.rs`). A decoded crate value keeps its ordinary runtime
shape, so its generated drop glue runs a destructor just as it does for a value made locally.
A panic is a thrown `RustPanic` (`lang/panic.ts`). A program's main thread reports each one as
it begins, as Rust's default hook does, so a panic `catch_unwind` stops is reported too, and
`resume_unwind` reports nothing. Each carries its payload as Rust's `Box<dyn Any + Send>` does:
a `&'static str` where the message formats nothing, a `String` where it does, and the value
`panic_any` or `resume_unwind` is handed, told apart by rustc's identities of `&'static str` and
`String`, which each call is handed (`lang/unwind.ts`). A hook `set_hook` installs is handed
each panic as it begins, with where it began (`PanicHookInfo`, `lang/panic.ts`): the program's
own `panic!`, `panic_any` and assertions hand their location, a `#[track_caller]` function or
closure takes its caller's as its last parameter before its glue (`caller0`, `locations.rs`),
and `Location::caller` is that location. The runtime's own panics carry the location their
call was handed, or their site of the standard library's, as the program places it
(`docs/panic-locations.md`). A caught panic payload carries the optional dynamic layout that
trait-object operations read. Rust's `Layout` is the memory-only `RustLayout`; `SortLayout`
adds the traits, name and identity used when generated collections operate on an element type.
`Location` debug output names its three fields `file`, `line` and `column`, as the pinned
standard library does.
A `LinkedList` is nodes linked both ways, so its ends and `append` take no walk and `split_off`
walks from the nearer end; its iterators snapshot what they lend, it compares, hashes and clones
as Rust's does element by element front to back, and it drops front to back, going on where an
element's drop panics (`collections/linked-list/`).
`OsStr`, `OsString`, `Path` and `PathBuf` are the array of their bytes, as a `Vec<u8>` is, so a
buffer grows by `RawVec`'s cap, `into_vec` keeps it, and a `&mut` of one is the array; text is
viewed as one by its UTF-8 (`path/`). A path is read by a port of Rust's `Components`, the
two-ended state machine of a Unix path, so its comparisons, its hash, `parent`, `file_name` and the
rest are Rust's; its `Debug` and `display` write as `Utf8Chunks::debug` and `ByteStr` do, call by
call. `Component` and `Prefix` are tagged objects, `Prefix`'s server variants holding two values.
`CStr` and `CString` are the array of their bytes, the nul last, a box or a shared pointer of
one the same array, and a `CString` a box whose room is its bytes, so `into_bytes` keeps that
room and `CString::new` of a borrow copies into room for the nul; a C string's `Debug` writes as
`ByteStr`'s, and its errors are classes, `FromBytesWithNulError` a tagged object (`ffi/`). A
`CStr` indexed from a position is a copy of its tail, panicking past its nul where it is
indexed, as `Index::index` tracks its caller, and `CStr::bytes` a class that points into the C string, whose `Debug` writes an address
of the object that stands for the C string's place, and the `c_char` its marker names.
`std::env` reads the host process under Deno and Node: its arguments past the runtime's own, its
environment in the host's order, and its working directory (`env/`). The environment is held as
Rust's process holds it, as bytes in its order. What the program sets is set on the host too, and
reads back as it was set. In a browser it is a Unix process with no arguments, an empty
environment and no filesystem. `current_dir`, `set_current_dir` and `current_exe` there give
Rust's `Unsupported` error. An `io::Error` of an operating system's code (`Os`) takes its kind
and text from a table of the platform's codes, written by `pixi run generate:errors` from
Rust's own `decode_error_kind` and `strerror_r` on that platform (`io/os-errors.ts`).
`last_os_error` gives the code the host's last failing call gave, as `errno` holds it: 0 until one
fails.
`std::fs` calls Node's synchronous `fs`, which Deno gives too, each path handed as its text where
its bytes are UTF-8 and as a `Buffer` of them otherwise, and each failure the `io::Error` of its
`errno` (`fs/`). Deno names a directory's entries by text, so there an entry's name is the UTF-8
of that text; in a browser every call gives Rust's
`Unsupported` error. Node names no `lseek`, so a `File` keeps its offset in the open description
its clones share, as the kernel's is; `try_clone` opens `/dev/fd/N`. `read_dir` reads
`opendirSync`'s stream, in the order `readdir` gives. `copy` copies from the descriptor it checked
to one it made with the source's permissions, as Rust's `io::copy` does. Where Rust's library
makes a call Node does not name, it takes Rust's own path for a system without that call:
`rename_noreplace` links then unlinks. `remove_dir_all` walks the tree through `/proc/self/fd` on
Linux, by descriptor as Rust's `openat` does, and elsewhere checks the root as Rust does and hands
the tree to the host's recursive removal, which works by descriptor too. Node has no `flock`, so a
lock another process held would go unseen: the back end refuses `File`'s locks where they are
called (`untranslated.rs`).
A vector, a deque and a heap keep `RawVec`'s cap beside the array that holds their elements,
grown as Rust's grows it by the layout of the elements, which the call that makes one hands
(`vec/capacity.ts`): a push that fills it doubles it, `reserve`, `extend` and `collect` reserve
as their `Spec*` impls do, a vector's own `IntoIter` collected back keeps its buffer, and an
`InPlaceIterable` adapter of one is collected in it where the layouts allow. Room asked for is
granted, as an allocation that succeeds, and refused with Rust's capacity overflow where the
layout cannot hold it, the count taken as the program holds a `usize`. A vector made where
nothing handed its layout keeps no cap, and reading it is an error. A `String` is a JS string,
as a `&str` is, except in a program that reads a string's capacity (`String::capacity`, or a
vector's capacity where a string hands a vector its buffer): the build decides that once for
every crate of the program (`rydshift_ir::capacity`, `Program::string_capacity`), and such a
program holds each `String` as the runtime's `RustString` (`string/`), its text, its length and
its cap, which every operation grows, keeps or makes as Rust's does (`StringHolding`,
`calls/string_objects.rs`). The checked UTF-8 constructors validate with the runtime's Rust
validator; their unsafe unchecked forms decode the caller-guaranteed valid bytes directly and
an owned one preserves its vector's capacity. What reads a string as text reads its `text`; `format!` and
`to_string` write it write by write through the formatter, `to_string` specialized by the type
as the standard library specializes it (`Display`'s `specToString`), so such a program's
formatting is never one template literal.
An uninitialized boxed value has the opaque `unknown` type until `Box::write` supplies its real
value, so an object-held `String` is not confused with the temporary empty allocation marker.
A `Cow`, of `str` as of anything else, is tagged with its variant (`borrow/cow.ts`). What it owns
is read as what it borrows through the record of `ToOwned`, whose `borrow` is the owned value
itself except for a `String` held as an object, which borrows as its text; a `Cow` of `str`
compares with text of another type by the text of each (`PartialEqText`), and conversion to a
boxed `str` moves that same text from either variant.
is read as what it borrows through the nested `Borrow` record of `ToOwned`, whose borrow is the
owned value itself except for a `String` held as an object, which borrows as its text; a `Cow` of `str`
compares with text of another type by the text of each (`PartialEqText`).
`Option::as_deref` maps a cell or lock guard to its `v`, while an `Arc` maps to the value its
shared runtime pointer holds.
A mutable slice is a view of its source; a mutable reference to that reference is a `Ref` place,
not the slice view itself. `chunks_mut` and `chunks_exact_mut` return disjoint views that write
through it, with the exact form omitting the trailing short window. A shared reborrow of a
mutable slice and an unsized slice used as a generic argument preserve that view representation.
A `&mut [T; N]` that part of a slice lends is an array whose element reads and writes reach the
slice (`vec/array-view.ts`'s `arrayProxy`). This covers `first_chunk_mut` and its kin,
`as_mut_array` and `TryFrom<&mut [T]>`. A `&mut [T; N]` of a whole array is that array itself.
`as_chunks_mut` lends a slice of such arrays, and writing an array into it writes its elements.
`as_flattened_mut` lends the arrays' elements through the same view (`vec/array-chunks.ts`).
`TryFrom<Rc<[T]>>` of `Rc<[T; N]>` hands back the same `Rc`.
A `&mut` of a shared reference, of a mutable one to a slice or an array, or of a function is a
reference object (`boxed_mutable_reference`): writing through it makes the reference view another
place, and leaves what it viewed as it was. Calling the function reads it from that reference.
Indices handed to slice, text and collection runtime operations keep the program's exact hybrid
or bigint `usize`; the operation checks the exact value before converting a valid array position
to a JavaScript number.
A float, and an integer in exponent notation with zeros of precision, is written in the parts
Rust's `flt2dec` and `exp_u64` render, each by its own `write_str` and its padding by
`write_char`, as a writer of the crate's sees Rust's (`fmt/numfmt.ts`, `num/float/parts.ts`).
`f32::classify` and `f64::classify` return the name of Rust's `FpCategory` variant, including
the subnormal category, and patterns compare that name.
An `io::Error` is either its `ErrorKind` or a kind beside the owned `dyn Error` handed to
`new` or `other` (`io/error.ts`). Its formatting, inner access and `Error::source` dispatch
through that object's vtable, and conversion from `ErrorKind` is the kind-only form.
Checked conversions from `char` to `u8` or `u16` return the runtime's distinct
`TryFromCharError`; checked `u32` to `char` conversions return `CharTryFromError`.
A concrete trait bound is proved where written and occupies no record argument; a bound that
mentions a parameter is handed its selected record. For a possibly unsized parameter,
`DynBound` selects the object-safe record when that parameter is instantiated with `Dyn`, and
the full record otherwise. A parameter known to be `Sized`, or a trait whose generic methods
make it unavailable as a trait object, takes the full record directly, so its generic methods
remain callable. Trait-object vtables carry the records of
every runtime supertrait transitively, so a standard trait such as `Debug` remains directly
reachable through multiple user-trait steps, and an `Iterator` supertrait can be called or
upcast to its runtime iterator. The record of `Any` of a trait object holds the identity of the
object's type, which the vtable proof carries last, as `typeId`, and `typeIdOf`, which gives the
identity of the value an object was made of from its vtable: generic code asks `typeIdOf` of the
value where the record has it. The record of an operator of an operator's object is a method that
is never called, as Rust applies no operator to an unsized value, and so are `report` of a
`Termination` object's, `into_iter` of an `IntoIterator` object's, and `get`, `getMut`, `index`
and `indexMut` of a `SliceIndex` object's, each of which takes its receiver by value; the last
carries the glue of what the object reaches where that is an element, as a position's record
does (`calls/records/vtables/never_called.rs`). A supertrait of those traits of an object of the
crate's has no record in its vtable: the record of the object's trait holds that never-called
record by the supertrait's name, as generic code bound by the supertrait is handed, and an upcast
to the supertrait's object keeps only the source vtable's glue. The record of `Hasher` of an object calls the
object's own methods through its vtable, and Rust's default over its `write` where the value's
impl leaves one out (`hash/forwarding.ts`); `BuildHasher`'s is the object's own (`hash/build.ts`). Every other trait of
the standard library's has no record of an object, as it is a marker, a callable, or not dyn
compatible. An object whose trait has a function supertrait holds the function it was made of as
its data, which a call of it calls, an upcast to the function's object is, and generic code that
takes a function is handed (`expressions/callable_objects.rs`). Local impl records are declared
after item bodies, in dependency
order, so an associated-type bound record is initialized before a record that embeds it. A
standard `From` that clones what a slice or an array borrows makes a vector, a boxed slice or
a shared slice of each element's clone by the `Clone` record its impl's proof nests, as `to_vec`,
`clone_from_ref` and `from_iter_exact` call it, each at its own location; a shared pointer of
text or elements takes what owns them, a tuple and an array of its parts are one array, and a
borrow of an option is its `as_ref` or `as_mut` (`expressions/conversions.rs`).
A handle of standard output or standard error, and its lock, are `undefined`: what makes one
is still evaluated. Every `io::Write` method on them, and `print!`, is their record's: standard
output's is a `LineWriter` of a kibibyte over the raw stream, made at its first write, so a write
counts and holds back what Rust's does and an abort loses what it buffers; standard error's is
the raw stream; `write_fmt` writes each piece by `write_all`, failing where the standard
library's own instance does (`io/streams.ts`, the raw streams in `io/io.ts`). The runtime
counts the bytes a reader or a writer gives exactly (`io/count.ts`): a number while safe, and a
bigint past 2^53, which only a crate's impl can give. An adapter hands such a count back as it
was given, adds counts wrapping as the standard library does, and prints a count past its buffer
exactly in its panic. Any other writer goes through an `IoWriteRecord`: a crate's impl, whose record
fills in Rust's `write_all` (by `write`, `WriteZero` where a write takes nothing) and
`write_fmt` (each piece by `write_all`, a panic where a formatter fails while the writer did
not); the runtime's for a `Vec<u8>`, a `VecDeque<u8>`, a `&mut [u8]` (which each write leaves to what it did not fill)
and the streams, handed to generic code with their counts made bigints by `wideWrites` or
numbers by `numberWrites` where a program holds `usize` so, and called directly with the count
converted where the call crosses; a box's and a `&mut`'s, those of what they hold; and a
`dyn Write`'s, through its vtable (`io/write.ts`). A `BufReader` keeps one buffer for its
life and whether a read has initialized it, and reads through the records of what it wraps, as
`Take` does; every reader's `readBuf` is told whether the buffer it reads into is initialized
and leaves that as Rust's `read_buf` leaves its cursor; a `BorrowedBuf` and its `BorrowedCursor`
are ports of Rust's (`io/borrowed-buf.ts`), filled from the start of the slice they lend, its
initialized part counted apart, so `read_buf_exact` and an `append` past the cursor's room
behave as Rust's do, which `read_to_end`, a `BufReader`'s fill
and `io::copy` read by; a `BufWriter` and a
`LineWriter` are made with the record of the writer they wrap, which their writes and their drop
reach it by, so the drop flushes through it unless that writer panicked (`io/buffered/`). An address is the runtime's: a
version-four one the number of its bits, a version-six one a bigint, an `IpAddr` and a
`SocketAddr` tagged with their variant, and a socket address an object its setters replace whole
through the `Ref` that borrows it, so a copy of one is itself; each parses as `core::net`'s parser
reads and hashes the bytes Rust's `Hash` writes on a little-endian target, and an
`Ipv6MulticastScope` is its discriminant, compared and hashed by it as its derived traits are
(`net/`).
Generic code is handed the layouts it sorts or grows by as `SortLayout` parameters after its
bounds' records (`layouts/`), and a function that meets a trait's method also those each call
of the method hands (`layouts/required.rs`). A record's member of a bound of an associated type
generic over parameters of its own takes, after the records of the bounds the type declares of
them, the layouts and codecs the impl's proofs need of them, which each use of the bound hands
(`items/impl_records/value/extras.rs`, `calls/records/own.rs`). A direct call carries its impl record's layouts
before the selected function's, and passes only the latter to the function itself. It composes
the layout of a type it builds of
those of its parts, as rustc lays the type out (`Layouts`, `slice/sort/compose.ts`, held to
rustc's by `pixi run test:layouts`). Where generic code reads the identity of a type it builds,
`Layouts.identified` looks it up in the program's table, which the crate's std-locations module
sets (`TypeId.setComposed`), by rustc's hash of the type as its item writes it and its atoms'
identities; a composed layout no generic code reads the identity of holds none. A size or offset through `2^53` is a number; a larger one is a
bigint, and composition converts both to bigint for exact arithmetic.
Runtime operations that read only memory layout accept any structural extension of `RustLayout`,
so the full `SortLayout` literals emitted at direct sites retain their comparison metadata.
A local `Clone`, `PartialEq` or `PartialOrd` record accepts the optional standard-library call
site even when its implementation does not track the caller; a tracking implementation forwards
that site into its function.
Callable types accept the two optional locations used by calls through `Fn` traits; an untracked
callable ignores them. Vector `partition` and `unzip` use the runtime's capacity-aware vector
paths, so their resolved `Default` and `Extend` proofs do not become runtime arguments.
Integer literals follow the same holding decision: fixed wide integers are bigint literals,
pointer-sized exact integers choose a number or bigint by magnitude, and every narrower literal
is within JavaScript's exact integer range.
Pointer-sized values returned by the number-counted runtime use that same hybrid representation;
the runtime's `2^64` sentinel for `usize::MAX` becomes the exact bigint value at the boundary.
An exact-mode `enumerate` is typed as the `MapIter` that crosses its number-held runtime index
into the program's hybrid `usize`, and its clone record composes the concrete enumerator clone
with the crossing mapper.
Pattern bindings whose declared type is a mutable reference keep a writable reference to the
matched place, including whole `ref mut` bindings represented by a shared pattern read.
Callable types accept the optional caller locations that calls through `Fn` traits may append;
closures without `#[track_caller]` ignore them as JavaScript ignores extra arguments.
`size_of`, `align_of`, their `*_val` forms, and `Layout::new` read that same layout. Concrete
queries use rustc's known answer and generic queries read the handed `SortLayout`. A trait
object retains the concrete layout from its unsizing coercion for dynamic `*_val` queries when
its erased value has a concrete sized layout; objects of unsized values leave it absent;
`offset_of!` remains the constant rustc resolves.
A value whose destructor reads layouts stores them under the runtime's destructor symbol where
it is built, beside any records of the destructor's bounds; its drop glue hands both to `drop`.
The same layout carries a reader for `mem::Discriminant`: standard enums and type parameters
therefore produce the discriminant integer whose `Debug`, `PartialEq` and `Hash` records Rust
uses, without depending on the TypeScript representation of a particular enum.
An `Atomic<T>` is an `AtomicCell<T>` whose concrete construction stores the integer namespace
that implements its wrapping and bitwise operations. The cell itself does not constrain `T` in
TypeScript, so a Rust `AtomicPrimitive` type parameter or associated type can occur in generic
functions and data types; rustc has already enforced that bound. The bigint namespaces give
`AtomicI128` and `AtomicU128` the same operations as every narrower integer atomic.
`MaybeUninit`, `Box::new_uninit` and `Box::write` erase to the value they initialize. Their IR
still records the wrapper, so dropping a `MaybeUninit<T>` never invokes the drop of `T`.
`Box::leak` gives the `&mut` of what the box held: an object is its own, and a value borrowed
through a `Ref` is held in a fresh `cell`.
A hasher of translated code is wrapped when generic code takes it through a `Hasher` bound, or
as the hasher a `BuildHasher` makes, so the runtime can call the translated impl's methods, and
is taken back out when that code returns it or drops it. A `BuildHasher` record keeps `build_hasher` and an overridden `hash_one` separately: maps use
the former, while a direct `hash_one` call uses the latter. A `ToOwned` record also keeps the
`Borrow` record Rust requires of its `Owned` associated type, so generic code can borrow an owned
value through that declared associated bound.
The standard `io::Write` implementations whose writer types are generated use fixed runtime
records; crate implementations and generic bounds use their generated or handed records.
`kernels/` is the package's second entry (`@rydshift/mirror/kernels`): its `Kernels` are the
float functions of `num/libm/` the port computes slowest, as Rust's own compiled to
WebAssembly, carried as text in the generated `kernels/bytes.ts` and compiled as the entry loads,
so nothing is fetched. A build with WebAssembly calls those in place of the port
(`rydshift_typescript/src/kernels.rs`, `runtime/kernels.rs`: which functions, and their names), and
one without is told which it calls. Nothing else imports the entry.

## `mirror/runtime_kernels/`

What the kernels are compiled from, and `embed.ts`, which writes
them into the runtime: `pixi run build:kernels`, which `build:mirror`, `test` and `test:mirror`
run first. One export for each kernel, Rust's own function. A function joins it where the port is much slower than it in
`tooling/oracles/std_oracle/benchmark.ts`, and where a faster port can be written exactly,
that comes first.
