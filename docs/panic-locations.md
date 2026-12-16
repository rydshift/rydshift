# Panic locations

A translated program reports a panic at the file, line and column Rust reports it at. Both back
ends report them (`PanicLocations::Reported` in their conformance descriptions), and the
conformance runner holds each panic's header to Rust's.

## Where a location comes from

- **A site of the program's.** The IR carries where Rust reports each panic that may begin there
  (`rydshift_ir`'s `PanicLocation`, files in `Crate::source_files`). The driver computes it as
  rustc's `span_as_caller_location` does (`resolve/spans.rs`).
- **A `#[track_caller]` callee.** `Call::caller` says the callee takes its caller's location,
  either the call's own (`CallerLocation::At`) or the one the caller was handed
  (`CallerLocation::Inherited`). In Swift, such a function takes `at location: Location`, and so do
  the runtime's tracked traits: the operators, `Index`, `Clone`, `PartialEq` and `PartialOrd` of
  `RefCell`, and `Ord::clamp` of an integer. `Call::site` is the location the call would hand a
  callee that tracks, whether or not the one it reaches does: Swift hands it to a requirement of
  the runtime's that takes one whichever impl meets it, which an impl that tracks none ignores,
  and hands nothing to one that takes none. A tracked impl of such a requirement has an
  untracked overload that hands the impl its definition location, as rustc's shim does
  (`rydshift_ir/src/located.rs`). Each located standard-library family produces a runtime call;
  any other shape at location attachment is an internal diagnostic. A call whose lowering does
  not pass the location on is an error at its span (`rydshift_swift/src/calls/mod.rs`). A call that cannot panic, as
  `NonZero`'s `into` gives the integer itself, hands its location to nothing.
- **A `#[track_caller]` island function.** Its export calls it with
  `rydshift_island`'s `support::tracked` on the line of the call, and a panic the island's hook
  locates on that line began where the program called the function. The binding takes its
  caller's location as any tracked function does and runs the call through the runtime's
  `Island.tracked`, which keeps that location while the call runs: a native island is told it
  through the support's `caller_site` and reports the panic there itself, as one that aborts must,
  and otherwise the island gives the panic no location and the host raises it at the one kept.
- **A `#[track_caller]` function as a value.** Rust reports the method of the `Fn` trait it is
  called through (`ops/function.rs`'s `call`, `call_mut`, `call_once`, std sites), or its
  definition where it is called through a reification shim. A function's value holds nothing,
  so each use of a local holding one is the function again, made for that use; the driver notes
  how each is called (`resolve/calls/function_uses.rs`): handed to a type parameter bounded by
  an `Fn` trait, coerced to a `dyn` of one (borrowed or boxed), or answered as an `impl` of one,
  through that trait's method; reified, through the definition. A method of a trait as a value
  carries the same (`ExpressionKind::TraitFunction`'s `caller`). A value stored before generic
  code calls it takes the location at that later call, so the call can supply the line of the
  `Fn` method it uses.
- **A trait's method that an impl tracks.** `TraitMethod::caller` (`RequirementCaller`) says
  whether a call of it hands the location: `Tracked` where the trait declares it
  `#[track_caller]`, `ImplTracked` where only an impl in the trait's own crate does (for a
  trait of the standard library's, in any of its crates), or where a public user trait may gain
  a tracked impl in another crate, so every crate that sees the trait agrees. A call through a
  bound hands the location of the call; an
  impl that does not track ignores it. Through a trait object Rust hands nothing for
  `ImplTracked`: the vtable holds a shim that calls a tracked impl with its own definition
  (`CallerKind::Tracked`'s `definition`). The same definition-location overload meets a standard
  or dependency trait requirement that takes no location. In Swift the protocol has a second requirement,
  `_shim_<method>`, which takes no location and which a trait object's entry calls; each witness
  meets both (`rydshift_swift/src/items/shims.rs`). `Function::requirement` tells an impl's
  method what its trait's calls hand.
- **A `#[track_caller]` closure.** Its type says it tracks (`Type::Function`'s `caller`), and a
  call of it (`ExpressionKind::CallValue`'s `caller`) hands the location of the call. A callable
  value carries that and the line of the `Fn` method as trailing parameters, so a tracked closure
  selects the former and a tracked function item selects the latter. Handed to generic code, Rust hands it the location of
  that code's own call; made a trait object, its shim hands the function trait method's line.
  Handed to a function of the standard library, it is wrapped in a closure that hands it where the
  library calls it, which the driver reads from the library's MIR as rustc does
  (`resolve/calls/library_sites.rs`). One the library calls from more than one of its lines, as
  `filter`'s is by each of the iterator's methods, is coerced by `CoercionKind::Tracking`, and the
  runtime hands it the line of each call itself (`resolve/calls/each_call.rs` lists those
  functions: the lazy adapters, `repeat_with`, `from_fn`, `successors` and `once_with`, and a
  `LazyCell`'s and a `LazyLock`'s `new`, which call it after the call that takes it returns, the
  last two from the line of the force by a shared or a mutable borrow; a slice's splits and `chunk_by`, the binary searches,
  `Vec::dedup_by`, `VecDeque::retain_mut`, and the folds of a chain, an array's iterator and
  `copied`); TypeScript's `Closure.tracking` marks it and the runtime's `at` hands it a site, and
  Swift's runtime takes it by an overload of its own type. One the library calls from no one place
  that the runtime sites is an error.
  Generic code does not know that what it is handed tracks its caller, so where the library calls
  one it hands on is found from each call of the crate's that hands it one
  (`resolve/calls/relayed/`), and written at that code's own call of the library. A borrow of one
  always calls it from the borrow's own impl, so it is handed as a closure that says so; an error
  where it is called from more than one place.
  Another crate's generic code is translated without knowing what is handed to it, so it tells
  each callable of a type parameter the lines itself: its own calls hand theirs, and where it hands
  one to the library it marks it with the line the library calls it from
  (`CoercionKind::Located`), or coerces it by `Tracking` where the runtime sites each call.
  TypeScript marks a tracked closure where it is made (`Closure.tracked`), so the runtime's
  `located` and its sited functions tell it from a callable that tracks nothing, which they hand
  as it is; Swift's generic code already hands every callable of a type parameter both locations.
  A borrow handed to another crate's code is handed as a tracked closure that reports the line of
  the borrow's impl of whichever function trait it is called through, which it reads from the
  trait line it is handed (`CallerLocation::Forwarded`, the runtimes' `forwarded`, and the
  oracle's `fnRefCall` to `fnMutRefCallOnce`). Only a library's call from no one place that the
  runtime sites, as a sort's of its comparator, is an error.
  Each method of an iterator's `map` hands the closure the core source line the location oracle
  recorded for it (`mapClosureCall`, `mapFoldClosureCall`, `mapTryFoldClosureCall`,
  `mapItemClosureCall`), matching the call Rust performs inside the adapter; the runtime's map
  keeps the function that takes it (`MapIter`). A proxy of an island
  function that calls the program's callable makes that call from the island's code, which the
  program does not see, so the program hands it the site of the island function instead of the
  line inside the island Rust would report.
  The driver gives a call of what may be tracked, a type parameter or a `dyn`, its locations
  whatever it holds. TypeScript hands them to anything it calls through generic code or a `dyn`,
  whose types take them as optional trailing parameters (a method signature, so a tracked
  closure's required ones fit), and a closure that tracks nothing ignores them. Swift represents a
  tracked callable with a trailing location while it is stored, and adapts it at generic and
  existential boundaries, a box or a borrow of one included. A function-pointer coercion remains refused because
  rustc itself crashes while compiling it.
- **A `#[track_caller]` async body.** It reports, at each step, the location the poll that
  resumed it was handed (`ClosureKind::Coroutine`'s `caller`). Every call of `Future::poll`,
  the one `.await` desugars to included, carries one: its own site, or the line of `Pin<P>`'s
  `poll` where it reaches the body through a pin (`Type::polled_through_pin`; `&mut F` and
  `Box<F>` need `F: Unpin`, which no async body is). The runtime's `Future.poll(_:at:)` hands it
  to the body through `Resumption`, and a body reads it with `Resumption.caller()`. The
  platform's executors stand for no Rust code and hand none: a tracked body one of them polls
  directly ends the process with an error that says so.
- **A check of the standard library's that the IR writes in the program.** Where the resolver
  writes a std impl's operation as the program's own, its check reports where Rust's does
  (`CallerLocation::Std`): `NonZero`'s negation is the integer's, which overflows at the site of
  `NonZero`'s impl for that width, also through a reference, and through a bound in Swift by the
  runtime's `NonZeroNeg`, which ignores the location it is handed. `NonZero`'s division of an unsigned integer cannot panic, so
  it is its own function (`NonZeroFunction::Quotient`, `Remainder`), and no checked operator.
- **An iterator's own method the standard library calls.** Where Rust's default of a provided
  method, an adapter, a consumer or a collection calls a method that an iterator of the program's
  writes for itself, a tracked one reports the line of the library's call. Each line is a
  `StdPanicSite` of the iterators family, which the location oracle places by running an
  iterator that notes where each of its methods is called (`location_oracle/iterators/`:
  `consumed.rs` for `next` and `size_hint`, `for_eached.rs` for `for_each`, `adapters/`, `folds.rs`
  and `tracked.rs`). The runtimes call the method at that site: a default reaches another where
  `ProvidedMethod::reached_at` says; an adapter calls its source's where its Rust type does; a
  box, a `&mut` and a trait object forward what Rust's impls forward; `extend` and `FromIterator`
  step by `next`, ask `size_hint` and call `for_each` as each of Rust's impls does, wrapping
  references in the `cloned`, `copied` or `map` Rust's impl steps them through
  (`std_item::extension::ReferencedItems`); a formatter's `entries` and `OsString`'s impls step
  their `for` loops by `next`. An iterator that writes none of these is reached by Rust's
  defaults at the same sites.
- **A gathering impl the standard library calls.** `collect`'s call of `from_iter`, `sum`'s of
  `Sum::sum` and `product`'s of `Product::product` are sites of the iterators family, which a
  shunt's gathering into an option or a result hands too; so are the calls of `Extend` methods
  that `partition`, a tuple's impls (a 1-tuple's forward to its field's own) and the defaults of
  `extend_one` and `extend_one_unchecked` make (`location_oracle/iterators/collected.rs`). A call
  the program makes of one of these methods through a bound hands its own location. Every
  method of their records and witnesses, the standard library's included, takes the location
  whether or not its impl tracks: in TypeScript before the glue of what it takes (after the item
  of `extendOne` and the count of `extendReserve`), in Swift last, as `at:`, which an impl that
  tracks none meets with an overload that drops it.
- **A site inside the standard library.** Some panics are raised in std code that is not
  `#[track_caller]`: overflow in `Sum` and `pow`, capacity overflow, a sort's order violation, a
  derived `clone` an adapter calls. Each is a `StdPanicSite` (`rydshift_ir/src/std_sites/`, one
  file per family, declared through `sites!`). Its file, line and column are constants of the
  toolchain, in the IR's `std_sites/table.rs` (`std_sites::location`), which `pixi run
  generate:locations` writes from the location oracle and which records the rustc commit it was
  written for. Code compiled with the standard library is named as rustc's build named it
  (`/rustc/<commit>/library/...`, and std's dependencies under `/cargo/registry/`); code the
  program instantiates is named from where the session reads the library's source, the local
  `rust-src` where it is installed, which the driver reads off the session's own name for
  `core::panicking`'s file and the crate carries as `Crate::std_source`. A driver of another
  rustc refuses the table.

## The runtime's table

Each crate's root module declares `crate._stdLocations`, a `StdLocations` of its families
(`collections`, `slices`, `iterators`, `text`, `library`), each a struct of one `Location` per
site (`mirror/swift/Sources/RydshiftMirror/lang/std-locations/`), in the order the IR's
`sites!` declares them. `pixi run generate:locations` writes those structs from the IR's sites
(`tooling/oracles/std_oracle/swift-locations.ts`), with the runtime tests' table, and fails
where the oracle located other sites than the IR declares. The Swift back end places each site from the IR's table
and the crate's `std_source`. The runtime reads a site as
`StdLocations.current.<family>.<site>`, and reading it before the table is set is a fatal error.

The table is set by:

- a binary's `@main` (`rydshift_swift/src/entry.rs`), first of all;
- the conformance runner's entries program (`conformance/check.rs`), which writes a panic's
  location as the fixture probe does: the last one the default hook saw, none where the program
  replaced the hook;
- an app whose own Swift code is its entry, which must call
  `StdLocations.set(<module>.crate._stdLocations)` before it runs anything translated. Each app
  in `tooling/testground/apple/` does so in its `App/main.swift`.

In TypeScript, a function of the runtime that Rust tracks the caller of takes `at?: Location`
last, and so do the methods of the runtime's records of the tracked traits; a call Rust hands a
location to is handed it last where its family did not hand it (`expressions/calls.rs`), and a
call whose lowering is no runtime call is an error at its span. `pixi run generate:locations`
writes the runtime's table as one constant per site, a `StdSite` of its file, line and column
(`mirror/typescript/src/lang/std-locations.ts`, from
`tooling/oracles/std_oracle/typescript-locations.ts`), which the runtime code that reports the site imports, so that a bundle keeps only the sites the
program reaches. The program places them: its crate writes a module of its own,
`<crate>.std-locations.ts` beside its island's loader, which every module of the crate imports
first, as any of them may be the first one loaded (`rydshift_typescript/src/std_locations.rs`),
and which sets where its build read the library's source (`Location.setStd`). The runtime reads
a site as `stdAt(SITE)` (`lang/std-site.ts`), which places it once per placement, and reading
one before the program set its source throws. A package's crate (`StdSource::Package`) sets the
source as rustc's own build names it (`/rustc/<commit>/`, `Location.setStdDefault`), which names
nothing of the machine that packaged it and which the program's own replaces, whichever loads
first; Vitest's setup places every site at the tests' own
location. Generated code declares each site it hands as a constant of its module
(`Location.librarySite`, `Location.compiledSite`) and reads it with `Location.stdAt`, as a
dependency is compiled without the program's source. A
`#[track_caller]` async body reads its caller as `Future.caller()`: the location of the poll
resuming it, which `poll` records while the body runs.

Runtime records also fix the caller at standard-library forwarding sites. This includes wrapper
and sequence comparisons and clones, set insertion checks, iterator adapter fields, and each
variant field selected by `Result`.

## Holding the table to Rust's

`tooling/oracles/std_oracle`'s binary `location_oracle` raises each standard-library site
natively and writes where Rust reported it. It is built with the `oracle` profile: optimized, with overflow checks. A
probe whose tracked method a std function calls panics in a `#[track_caller]` helper, as a closure
between would report its own location. `pixi run generate:locations`
(`tooling/oracles/std_oracle/generate-locations.ts`) writes the table from it, and
`pixi run test:locations` (`check-locations.ts`) compiles an empty binary with the driver and requires every site of the
generated table to be either:

- located by the oracle at the same file, line and column; or
- listed by the oracle as unreachable (`iterators.rs`'s `UNREACHABLE`). These overflow only once
  more than `usize::MAX` items are counted (`count`, `position`): their counters live in std's own
  closures, so no iterator can start them near the limit, and no machine steps through that many
  items. The generator locates each by the expression that overflows in the function that holds
  it, as Rust reports a binary operation at its left operand and an assignment at its target.

A case that ends or breaks its process (a panic during cleanup, a failed spawn, a thread-local
read during its destruction, a broken pipe) runs in a child of the oracle (`children.rs`). The
child runs that one case and returns from `main`, so it never starts children of its own.

A std operation that Rust compiles without overflow checks is no site, even where it could
overflow, and neither is one whose panic is another site's: `Filter::count` sums through `Sum for
usize`, so it overflows where `integerSumUsizeOverflow` does. `Enumerate`'s `next_back`, `nth_back`, `rfold` and `try_rfold` add their count without
`#[rustc_inherit_overflow_checks]`, so the prebuilt standard library wraps there, and the
runtime wraps too.
