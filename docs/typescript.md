# The TypeScript back end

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
UTF-8 text, including writes through a generic `&mut str` range. Map records carry the selected
borrowed-key hashing, equality, and ordering records.
Generated drop glue for an ADT takes its const arguments as values alongside the value being
dropped. It hands them to the `Drop` impl before bound records and type-parameter glue, so two
instantiations such as `Buffer<3>` and `Buffer<64>` run their destructor with distinct constants.
`Pin<Box<T>>` is held as the boxed value. Its mutable projection is emitted as a reference
with a getter and setter, so assigning through `Pin::as_mut` writes the original local.
An escaping mutable reference is either a `Ref<T>` place or an object kept in place. Generic
`mem::replace` and `mem::swap` distinguish those at runtime; object replacement transfers own
property descriptors to a fresh old value and installs the replacement's descriptors on the
stable object, so erased iterators, futures, formatters, builders, guards and task objects need
no type-specific downcast.
`Option::as_deref` dispatches custom and generic payloads through their selected `Deref`
record. Standard erased wrappers, including `Pin` and `ManuallyDrop`, keep the represented
value, while a non-text `Cow` maps its present variant through `Cow.deref`.
Slice joining and concatenation similarly dispatch generic parts through their selected
`Borrow<str>` or `Borrow<[T]>` record before calling the text or vector runtime operation.
`ControlFlow` uses the runtime `Result` shape, with `Continue` as success and `Break` as
failure, including its variant-specific drop behavior and `?` branching.
Web bindings represent a Rust `char` as a JavaScript string and validate that a platform result
contains exactly one Unicode scalar.
`std::hint::spin_loop` emits no JavaScript operation, matching the hint's lack of semantic
effect while leaving scheduling to the JavaScript host.
Patterns of tagged standard enums, including both variants of `TryLockError`, compare the
runtime object's `tag` and read its numeric payload where the variant holds one.

## `mirror/typescript/`

`@rydshift/mirror`, the runtime the generated code
imports. Published on npm; `pixi run build:mirror` builds its `dist/`. Its float
functions (`src/num/libm/`) are a port of Rust's `libm`; nothing in it is itself
WebAssembly. Its sources are one directory per family, named for the family's path in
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
`RcValue<T>` keeps generic `Rc<T>` accurate when `T` is instantiated with a trait object,
whose vtable travels beside the shared pointer rather than inside it.
Borrowed map and set queries use dedicated runtime functions carrying `Borrow<K, Q>` and the
query's own `Hash` and equality or order records; hash tables hash `Q`, not the stored `K`.
The `Process` namespace reads the current Deno or Node process identity and uses the single
page identity where no host process exists.
`PartialEq` records also carry whether Rust's `Eq` marker holds, which lets generic `Rc`
comparison select Rust's identity-first specialization.
`Debug` records carry the corresponding trusted random-access marker for generic `Zip` output.
An iterator is the same (`Iter.map(iterator, f)`), so generated code wraps calls where Rust
chains them; the iterator class keeps only what an adapter overrides (`next`, `nextBack`,
`sizeHint`, `len`, `drop`). Each function gives the exact class it makes (`Iter.map` a
`MapIter`), and the back end types an iterator as the class of its Rust type
(`types/iterators.rs`). A record of `Clone` of an iterator or a closure is a function of
its namespace (`iter/clone.ts`: `Iter.cloneMap(source, mapper)`; `Closure.cloneRemade`),
handed the records the Rust type's `Clone` impl asks for, in its order
(`StdIterator::clone_parts`); a record of `Copy` of a closure or a function is its record of
`Clone`. A crate iterator's `fold` takes the record's ordinary two-argument
folder. Its body calls that folder without the caller-location parameters used by unconstrained
generic callables, so the record satisfies the runtime iterator witness and Rust's defaults
dispatch through it. Its nightly `try_fold` is another record member, with the result parameter
represented as `ControlFlow<Stop, Accumulated>` and `Try::from_output` as `proceed`; the runtime's
short-circuiting defaults call that member when the impl supplies it. A record of `Debug` of an iterator is likewise a function of
`IterDebug` (`iter/debug.ts`), handed the records of what the iterator holds, its source or its
items, and writes the state Rust's type keeps (`format/iterator_debug.rs`). A function that consumes an `impl IntoIterator` (an `extend`, a
formatter's `entries`) takes it through `consume` (`iter/consume.ts`), which drops an iterator
once it ends. No namespace exports a function named `then`: a module with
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
exports, throwing a panic that unwound inside it as the `RustPanic` it is. A value that
is one value of the machine crosses as itself through the codec of its type (`codec.ts`:
`Island.u32.lower`, `Island.u32.lift`). Anything more crosses as bytes (`wire.ts`): the
arguments are written into what `Island.begin` gives, `Island.send` calls the export and
gives its answer to read, and each value is written and read by the `encode` and `decode`
of its codec (`Island.text`, `Island.vec(Island.u8)`, `Island.option(...)`); a tuple, a
struct or an enum has its codec written out in place by the back end, over the codecs of
its parts. Only the `write*` functions of `wire.ts` touch a writer's buffer, since making
room may replace it. What
the host provides is listed twice, here and as `WasiFunction` in the back end's
`runtime/island.rs`, which is what a built island's imports are checked against
(`island/check.rs`): add to both. The host writes
what the island writes through the io module, behind whatever of a line the program has
waiting, so the two keep their order. A host import never throws, since Rust code is on
the stack: it answers with a WASI error number. `proc_exit` is the one that cannot return,
so `std::process::exit` inside an island is exact where there is a process to end and not
in a browser, where it unwinds through the island. An island compiled for threads imports
its memory: `Island.load` makes it shared, as large as the import section asks
(`memory.ts`), and every thread is a worker of the runtime's (`thread.ts`) over the same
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
`Browser.promise` is a future over a promise, `Browser.spawnLocal` polls a future on the
event loop, `Browser.detect*` detect features, and `Browser.gated` reaches a member an engine
may lack, which generated code reaches only with its feature's token.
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
call was handed, or their site in the program's table of the standard library's
(`docs/panic-locations.md`).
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
A `Cow`, of `str` as of anything else, is tagged with its variant (`borrow/cow.ts`). What it owns
is read as what it borrows through the record of `ToOwned`, whose `borrow` is the owned value
itself except for a `String` held as an object, which borrows as its text; a `Cow` of `str`
compares with text of another type by the text of each (`PartialEqText`).
`Option::as_deref` maps a cell or lock guard to its `v`, while an `Arc` maps to the value its
shared runtime pointer holds.
A mutable slice is a view of its source; `chunks_mut` and `chunks_exact_mut` return disjoint
views that write through it, with the exact form omitting the trailing short window.
A `&mut` of a shared reference, of a mutable one to a slice or an array, or of a function is a
reference object (`boxed_mutable_reference`): writing through it makes the reference view another
place, and leaves what it viewed as it was. Calling the function reads it from that reference.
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
mentions a parameter is handed its selected record. `DynBound` selects the object-safe record
when that parameter is instantiated with `Dyn`, and the full record otherwise, so methods with
`Self: Sized` do not prevent generic code from accepting an object. Trait-object vtables carry the records of
every runtime supertrait transitively, so a standard trait such as `Debug` remains directly
reachable through multiple user-trait steps, and an `Iterator` supertrait can be called or
upcast to its runtime iterator. A standard `From` that clones what a slice or an array borrows makes a vector, a boxed slice or
a shared slice of each element's clone by the `Clone` record its impl's proof nests, as `to_vec`,
`clone_from_ref` and `from_iter_exact` call it, each at its own location; a shared pointer of
text or elements takes what owns them, a tuple and an array of its parts are one array, and a
borrow of an option is its `as_ref` or `as_mut` (`expressions/conversions.rs`).
A handle of standard output or standard error, and its lock, are `undefined`: what makes one
is still evaluated. `io::Write`'s `write`, `write_fmt`, `write_all` and `flush` on them write what
`print!` would, bytes as they are, through the one line buffer standard output keeps as bytes
(`io/io.ts`). Any other writer goes through an `IoWriteRecord`: a crate's impl, whose record
fills in Rust's `write_all` (by `write`, `WriteZero` where a write takes nothing) and
`write_fmt` (each piece by `write_all`, a panic where a formatter fails while the writer did
not); the runtime's for a `Vec<u8>`, a `VecDeque<u8>`, a `&mut [u8]` (which each write leaves to what it did not fill)
and the streams, their counts made bigints by `wideWrites`
where a program holds `usize` so; a box's and a `&mut`'s, those of what they hold; and a
`dyn Write`'s, through its vtable (`io/write.ts`). An `IpAddr` is tagged with its variant, a version-four address the number of its
bits and a version-six one a bigint (`net/ip.ts`).
Generic code is handed the layouts it sorts or grows by as `SortLayout` parameters after its
bounds' records (`layouts/`), and a function that meets a trait's method also those each call
of the method hands (`layouts/required.rs`). A direct call carries its impl record's layouts
before the selected function's, and passes only the latter to the function itself. It composes
the layout of a type it builds of
those of its parts, as rustc lays the type out (`Layouts`, `slice/sort/compose.ts`, held to
rustc's by `pixi run test:layouts`); its composed type name is also a structural identity, so
types built from impl and method parameters stay distinct at run time. A size or offset through `2^53` is a number; a larger one is a
bigint, and composition converts both to bigint for exact arithmetic.
`size_of`, `align_of`, their `*_val` forms, and `Layout::new` read that same layout. Concrete
queries use rustc's known answer and generic queries read the handed `SortLayout`. A trait
object retains the concrete layout from its unsizing coercion for dynamic `*_val` queries;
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
A hasher of translated code is wrapped when generic code takes it through a `Hasher` bound, so
the runtime can call the translated impl's methods, and is taken back out when that code returns
it. A `BuildHasher` record keeps `build_hasher` and an overridden `hash_one` separately: maps use
the former, while a direct `hash_one` call uses the latter. A `ToOwned` record also keeps the
`Borrow` record Rust requires of its `Owned` associated type, so generic code can borrow an owned
value through that declared associated bound.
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
`mirror/kernel/benchmark.ts`, and where a faster port can be written exactly, that comes first.
