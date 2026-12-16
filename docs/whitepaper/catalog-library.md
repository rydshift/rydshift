# Decision catalog: the library and the platform

### 5.10 Naming

- **Translation:** a value's `snake_case` name in `camelCase`, an inherent `new` as `make`.
  Every binding is handed out from the names already in
  scope: a taken name gets a number (`value2`) and a reserved word an underscore
  (`try_`). The runtime's names are taken in every module, so a local called
  `ok` becomes `ok2`, and a runtime export is imported under a `Mirror` alias
  only when an item of the module has its name. Names the compiler makes up by
  position (`dictionary0`, `argument1`) have a shape nothing else is given.

### 5.11 Collections and iterators

- **Translation:** `Vec`, arrays and slices are JavaScript arrays operated on by the
  runtime; maps and sets are runtime classes of fields, operated on by the functions of
  their namespaces; iterators are lazy, in Rust's evaluation order. A hash map or
  set of `RandomState` iterates in the order of insertion, which is one order its
  random hasher can give. One with a hasher of its own keeps its entries in a port
  of hashbrown's table, control byte for control byte: each key goes where its
  hash puts it, a probe compares keys in the order Rust's does, a bucket freed
  inside a full group becomes a tombstone, and a table of tombstones rehashes in
  place, so the map iterates in Rust's order. The table reads its control bytes in
  the groups of the target the crate is compiled for (sixteen with SSE2, eight with
  NEON or hashbrown's generic word, whose arithmetic also matches the byte above a
  match). Either map hashes a key once for each operation, as std's does, nothing
  to look one up in an empty map, and every key again when its table grows or
  rehashes, at the sizes std's grows at, which follow the size of an entry;
  generic code is handed that size by its callers, and where nothing can hand it
  (a trait's method generic over the key, a destructor), the table grows as for
  entries of four bytes or more. The state a map makes its hashers with is kept,
  cloned and dropped as Rust's is, before the entries it hashes.
  A value's `Hash` makes the calls on its hasher that Rust's makes, call for
  call, so a hasher sees what Rust's would: `DefaultHasher` is SipHash-1-3 with
  the keys `new` gives it, and its `finish` is Rust's. A hasher of the program's
  is wrapped where generic code takes it, its impl's methods called and Rust's
  defaults written for the rest; generic code may take one only as a hasher, by
  itself or borrowed, and never give it back, since what it holds is the wrapper.
  A `BTreeMap` and a `BTreeSet` are a port of std's B-tree: a search compares a key
  with the keys of the nodes Rust's tree of the same shape holds, in its order,
  and the tree is split, merged and rebalanced as Rust's is. The sorts, selection and `BinaryHeap` are ports of Rust's: they compare in Rust's
  order, leave equal elements of an unstable sort where Rust does, and leave a slice as Rust's
  guards do when a comparison panics. Which small sort and partition they use follows the
  layout of the element type, which the compiler gives each call. Generic code is handed the
  layouts of the types built from its parameters that it sorts by whoever calls it, or builds
  the record of its impl, as it is handed dictionaries; a method of a trait that sorts values
  built from its own type parameters is handed them by each call through the trait, which
  knows those parameters, and a destructor that sorts one captures that layout where its value
  is built, since drop glue otherwise knows nothing to hand it. An iterator gives the size hint Rust's does, which is what a
  collection reserves by, also through the record generic code is handed. A
  standard iterator is typed as the runtime's class for its Rust type, and its
  clone is a function of the runtime's for that class, which the compiler hands
  the records of `Clone` the type's impl asks for: of the iterator it adapts, the
  closure it calls, the values it holds. What it borrows is shared. `cycle` keeps
  such a clone and runs a clone of it again each time it ends, as Rust's does. `fuse` drops an
  iterator that is not `FusedIterator` when it ends, and so do `flatten` and `flat_map` the
  iterator they flatten, through the fuse Rust's hold it by; `chain` drops each half when it
  ends, and `flatten` each inner iterator, as Rust's do. A value that is iterated through
  `IntoIterator` and is not the standard library's, one of the program's or one generic code
  is handed, is made an iterator by its own `into_iter` and stepped by that one's `next`,
  through the record of `IntoIterator` generic code is handed like any other: wherever the
  standard library takes `impl IntoIterator`, in a `for` loop, and as what `flatten` and
  `flat_map` flatten. What an `extend` or a formatter's `entries` consumes is dropped once it
  ends, or as a panic unwinds out of it.

### 5.12 Modules and output layout

- **Strategies:** the import extension style (`imports`: `ts`, `js` or `none`) and the
  runtime library specifier (`runtime`), for the whole program, as every module names the
  others alike.
- **Default:** one ES module per Rust module, with `.ts` relative imports and
  the runtime imported from `@rydshift/mirror`. A library crate's root is
  `index.ts`; a binary crate's is `bin/<name>.ts`, an entry module that runs
  `main`.

### 5.13 Formatting

- **Scope:** `format!`, `println!`, `write!`, `Display` and `Debug`.
- **Strategies:** `exact` (the runtime implements Rust's format specification,
  including width, precision, alignment, `{:?}` and `{:#?}`) or `template`, for any scope:
  `format_args!` is one template literal, made where the arguments are. An integer, a `bool`,
  a `char` and text are written into it as they are, which is what their `Display` writes, and
  any other value by its `Display` (`Fmt.shown`), once for each placeholder and in their order,
  as Rust's formatting writes them, so a float is written as Rust writes it. A placeholder with a
  width, a precision, a fill, an alignment, a sign, `0` or `#`, or one of any trait but
  `Display`, is rendered by the exact formatter and inserted into the template. What differs is
  when the text is made: where the arguments are, not where they are written, so an implementation
  that fails on its own panics there.
- **Default:** `exact`. An implementation that fails on its own, giving `fmt::Error` where
  nothing it wrote to did, ends the write there: `write!` into a `String` gives the error with
  what was written kept, and `format!`, `to_string` and printing panic, with Rust's messages.

### 5.14 Async and concurrency

- `async fn` and async blocks translate to lazy futures that make progress only
  when polled, as in Rust. A platform operation that gives a promise gives a
  future over it (§5.18), and the browser crate's `spawn_local` polls a future on
  the event loop, again whenever its waker is woken.
- Threads are WebAssembly: an island compiled with wasm threads over shared
  memory, never workers, which share no memory and would give each thread a copy
  of what it captures. Each thread is a worker that instantiates the island over
  that memory, started by one that never waits, and a page that uses them is
  served cross-origin isolated and runs the island in a worker, since its main
  thread may not wait. Workers are the browser crate's, for running code off the
  page's thread with messages both ways (`multithreading.md`).
- An `.await` is the future's poll, looped while it is pending, yielding between
  polls: the loop rustc writes for it, without the `match` around each poll.
- A function reachable from outside its crate that gives a future, such as a
  public `async fn` or an async method of a public type, is exported twice: under
  its own name it gives a JavaScript caller a promise, which the runtime drives on
  the event loop, polling on a microtask and again whenever the future's waker is
  woken, and which a panic rejects; under `<name>Future` it gives the future, which
  every Rust caller, in its crate or another, calls.
- **Default:** futures are generator-backed and polled by the program, so
  executors written in Rust work unchanged.

### 5.15 Dependencies

- Every dependency is translated, by the same compiler and to the same standard
  as the user's crate. There is no second mode with different rules for
  third-party code.
- What is generated of a dependency is what the user's crate reaches of it, and
  whatever that reaches in turn. An item that cannot be translated fails the build
  only where something translated reaches it, and the error names the item that
  reaches it and where in the dependency the cause is.
- Widely used crates are translated ahead of time and published as packages on
  JSR. A registry records which crate versions and feature sets have a published
  translation; a dependency found there is imported from its package, and one
  that is not is translated as part of the build.
- Generic code takes dictionaries instead of being monomorphized, so one
  published translation serves every instantiation. A translation is specific to
  a crate version, a feature set and the compiler's naming and calling
  conventions, so the registry is keyed by all three. An entry also lists the
  items its translation lacks, which a build that reaches one refuses. It names
  each by its path within its crate, which every build of the crate gives it: the
  crate's own identity is cargo's, and differs with each profile and dependency
  graph the crate is built in.
- A dependency's functions that need an island are compiled into the island of the
  package that reaches them: a program has one island, and one copy of each static.
  A published package has the island of its crate, for a program with none; a program
  with an island holds the crate's island functions in its own in place of that one, so
  its statics are never in two.
- Procedural macros and build scripts run natively during analysis and are never
  translated.

### 5.16 WebAssembly

- **Scope:** Rust that JavaScript cannot express exactly: `unsafe` memory, raw
  pointers, unions, layout queries, SIMD, threads. WebAssembly is not a way to consume a
  dependency; dependencies are translated (5.15).
- **Opt-in:** `islands = true` in `rydshift.toml`, or `--islands`. Without it, code that needs
  WebAssembly is rejected at its span: the Rust is too complex to compile without
  WebAssembly, and the fix is to opt in or to simplify the code or its
  dependencies.
- **Ports first:** whatever TypeScript can compute exactly is ported, even where
  WebAssembly would be faster, so that it never depends on the opt-in. Float math
  is the first case (5.1).
- **Runtime kernels:** the float functions the port computes slowest, compiled from
  Rust's own to WebAssembly and carried by `@rydshift/mirror` in a second entry,
  `@rydshift/mirror/kernels`, which compiles them as it loads. A build without WebAssembly uses the port; a build with it
  calls the kernel, with identical results and less time per call. On a build without
  it, the compiler notes which such functions the crate calls. A function becomes a
  kernel only where no faster port can be written exactly: `hypot` and `cbrt` got one
  instead. The standard library compiled the same way is the reference every port is
  verified against.
- **Islands:** a function the compiler cannot translate, whose signature can
  cross the boundary, is compiled by rustc and called through a generated
  TypeScript function of the same name and signature. The rest of the crate is
  translated as usual. The whole crate is compiled a second time for
  `wasm64-wasip1`, or `wasm64-wasip1-threads` when anything set aside runs
  threads, WASI with 64-bit memory, so a pointer is as wide as where the crate
  is analysed, with one export written into it for each island function, so
  an island function calls whatever else the crate has as Rust does, and what
  only island code calls needs no export and may take anything.
- **What crosses:** by value. A number, a `bool` or a `char` is one value of the
  machine. Text, vectors, arrays, tuples, options, results, and the crate's
  structs and enums of plain data cross as bytes, in one little-endian form both
  sides are tested against. A shared borrow is held by the export and lent for
  the call; a mutable one is written back when the call ends, however it ends.
  A formatter crosses as its options: the island formats with a formatter of the
  same fill, alignment, sign, width and precision, and what it wrote is written
  where the formatter writes, indented as deep as pretty output is there.
- **Values that stay in the island:** a struct, an enum or a union with a raw
  pointer or a union in it has no form in TypeScript. Its values live in the
  island, boxed, and the generated code holds each by a handle: the address of
  its box. Whatever reads or builds its fields, or tells its variants apart, is
  set aside with it, so the code that only moves such a value, lends it or keeps
  it in a collection is translated. A handle crosses by itself, by reference, or
  given back in an option or a result. When the generated code lets go of one,
  the island drops the value, destructor and all. A value of a type generic over
  what it holds records which instance it is as it is given, and the type's one
  drop and copy exports go through that record. A value of a type that is `Copy`
  is copied in the island into a box of its own, through the type's copy export,
  and the program frees it when nothing reaches it. The impls of the traits of a
  type nothing translated has a value of are the island's.
- **Exactness:** an island is Rust on a target of its own, and is held to the
  program the crate was analysed as. A panic unwinds inside it, with every
  destructor run, and goes on through the TypeScript as the panic it is, so the
  island's standard library is built to unwind. What the island prints goes
  through the program's own output, in order. A pointer is as wide there as
  where the crate was analysed, so `usize` and `isize` cross as the values they
  are, and a layout query whose answer differs between the two targets stops the
  build at the query. What is written into the
  crate moves no line of it. Float functions the island computes are Rust's own
  `libm`, which is what the runtime ports.
- **Rejection rule:** code that needs WebAssembly and whose signature cannot
  cross the boundary (it takes a closure, a trait object or a collection other
  than a vector) is rejected with or without the opt-in, unless nothing
  translated can reach it. This is the only Rust the compiler refuses outright.
- **By name:** an `[island]` table in `rydshift.toml` sets functions, methods and
  whole modules aside whatever they need, by path. A path that names nothing, or
  several things, or a thing that cannot be an island function by name is an
  error, so a renamed function cannot silently leave the island.
- **One program, one island:** a binary's island holds its library's island
  functions too, and the library takes the binary's island in place of its own,
  so a program has one copy of each static, as it does natively. What only island
  code uses is compiled into the island and never translated; a static that
  holds state and that both sides reach is rejected.

### 5.17 Callers of the translated code

- **Scope:** who calls generated code. A program is Rust from end to end: it is
  started by its entry point, and JavaScript calls into it only where the
  platform calls a closure the program handed it through `rydshift::web`,
  whose binding converts each value.
- **Rule:** nothing is checked on entry. rustc checked the type of every
  argument at every call, and the generated code takes that as given, as the
  Rust does. What hand-written JavaScript passes to a generated function is
  outside what the translation is defined for.
- **Exports:** a generated module exports what Rust exposes and what another
  generated module imports.

### 5.18 The browser

- **Scope:** Rust that drives a page: the DOM, events, timers, `fetch`, storage,
  and every other API of the platform.
- **Bindings:** `rydshift::web` is ordinary Rust, generated from webref's
  WebIDL. Each item carries `#[rydshift_tool::web(..)]`, which only rydshift reads: a
  handle type per interface, a function per way a member can be called, a struct
  per dictionary, an enum per enumeration, union and set of exceptions. A call of a
  binding is the platform's own operation in the generated code
  (`element.textContent = text`), each value converted where its representation
  and the platform's differ. An operation of more arguments than a Rust function
  takes in the tree takes a struct of them by name, handed as the arguments in
  order. Without a browser no value of a handle exists, so nothing reached from
  one runs natively.
- **Engines:** browser-compat-data decides what is generated. What is Baseline
  widely available is plain; what only some engines ship takes a token that only
  `detect` gives, `Option` of it, so rustc makes the program handle the engine
  that lacks it; what no engine ships, or what the data do not know, is left out.
  A member of a dictionary or a value of an enumeration only some engines take is
  held with its token. Its detection calls each operation that takes it, stopped
  before the operation runs: the platform converts every argument first, reading a
  dictionary's members in a fixed order, so a probe hands objects that report what
  is read and throw at whatever is read after the probed place. Where nothing is
  read after it, nothing can detect it: such a member is a plain field, which an
  engine that does not know it ignores, and such a value is taken only from one
  the platform gave, since an engine rejects a value it does not know.
  A difference only in behaviour is typed to what every engine does: a promise
  only newer engines give is `Option` of its future, an event an engine still
  dispatches as a parent interface is typed as the parent, and so is what a member
  gives where an engine shipped the member before the subclass the specification
  now names. What the data cannot say and the engines were seen to do, such as a
  member of a dictionary an engine leaves out, is a table the web testground's tests
  check in each engine.
- **Throwing:** a member returns `Result` of what its specification's algorithm
  throws or rejects with, read from webref's extracted algorithms through what
  they call. Where there is no algorithm, Gecko's IDL says whether it throws but
  not what, and a promise may reject with anything. Any other exception is a
  panic.
- **Types:** the TypeScript declarations of every bound interface are generated
  from the same IDL, so generated code type-checks against exactly what is bound,
  without `lib.dom`. A member only some engines ship is optional in them. What
  the platform takes is declared as broadly as it takes it (any function where it
  calls back, any iterable for a sequence, a `URL` for the text of one), and a
  scope's constructors are globals rather than members of its interface, so a
  value TypeScript's own library types is one of the bindings' where the two
  agree on the platform.
- **Islands:** an island has no browser. Island code that calls a binding is an
  error where it does.
