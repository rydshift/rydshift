# The driver

The launcher and the compiler: a rustc driver and its pipeline of stages.

## `cargo_rydshift/`

`cargo rydshift`, the launcher, on a stable toolchain. It installs the
nightly the driver is built against, with its components, where rustup has not
(`toolchain.rs`, whose pin a test holds to `rust-toolchain.toml`), finds the driver
(`RYDSHIFT_DRIVER`, or the one installed for its version under `RYDSHIFT_HOME`, by default
`$CARGO_HOME/rydshift`, which it installs where it is not), and runs it with that toolchain's
`lib` first on the library path (`driver.rs`): the driver has no rpath, and every session cargo
runs it in inherits the path, and so does the home, which the driver finds plugins under.
`install.rs` is `cargo rydshift install <crate> [--version <version> | --path <dir>]`: it builds
the plugin with the driver's toolchain, asks it its capabilities, refuses one built against
another `rydshift_ir`, and lists it in `$RYDSHIFT_HOME/plugins.toml` by the back end it is
(`rydshift_ir::plugin::Installed`), which a build names it by.

## `rydshift_driver/`

The compiler, a rustc driver and a pipeline of stages. Its binary is
`rydshift-driver`, which the launcher runs. On Linux and macOS it allocates with jemalloc, in
place of the C library's `malloc`, as rustc's own binary does: the compiler is faster on it, and
its background thread hands freed memory back while a build waits on its island's. A crate the
wrapper compiles without the compiler's callbacks is compiled by rustc in the wrapper's place
(`exec`), so the wrapper holds no memory beside it.
  - `src/driver/`: the command line (`build`, `compile`, `package`, `island-toolchain`,
    `replay`) in `mod.rs`; the build
    of a package or of a workspace in `build/`: the settings of each package (`settings.rs`), its
    analysis (`package.rs`) and the cargo run that does it (`check.rs`), and then the islands of
    all; what cargo says of the crates of a run in `messages.rs`; what a crate is to a build, one of its package's or a dependency, and how cargo is told, in
    `roles.rs`; the cargo wrapper mode, which tells one from the other, in `wrapper.rs`, and the
    rustc callbacks that run the compiler after
    analysis in `callbacks.rs`. Every session, the island's included, proves traits as stable
    Rust does, with the next solver for coherence alone (`stable_solver`), and so does a crate
    the island compiles as cargo asks, by `STABLE_SOLVER`: the nightly's default proves with it
    everywhere, which infers otherwise and rejects crates stable compiles
    (`fixtures::where_clause_inference`, `fixtures_islands::island_dependency`). With `RYDSHIFT_KEEP_RUNS` naming a directory, the wrapper keeps
    each run, its arguments, environment and directory, as `<crate>-<hash>.json` there, and
    `replay` runs one again alone (`kept.rs`): `pixi run replay <file>`, which takes
    `RUST_BACKTRACE` from the shell that runs it, or `replay:gdb`, which stops where it crashes and
    prints the frames. `dependencies.rs` generates what the package reaches of its
    dependencies once it is analysed; `registry.rs` reads the registry of published
    translations (`registry.toml`, beside the crate's manifest) and `packaging.rs` finishes a
    `package` build; `freshness.rs` stamps what an
    analysis depends on and `resume.rs` keeps what an earlier build did under the same stamp,
    finished or not (`docs/building.md`). `island/` builds a
    crate's island: `build.rs` is the second cargo run and the checks on what it produced,
    `shared.rs` what the islands of a build's packages write into the crates they share,
    `units.rs` which of those cargo kept were compiled with it,
    `exports.rs` what each then exports of them,
    `session.rs` the rustc session inside it, whose file loader writes the exports into the
    source as it is read, `file.rs` the package written around a file `compile` is given,
    `target.rs` the target as cargo is told it, and `toolchain/` what an island of each target
    is compiled with, made the first time a build needs it and kept under the
    launcher's home (`RYDSHIFT_ISLAND_TOOLCHAIN` moves it), which `rydshift island-toolchain`
    makes and lists (`docs/building.md`).
    `link.rs` keeps each crate's IR for the crates that link it and finds it for one, and
    keeps what each crate of the package reaches of its dependencies. `back_end.rs` is the
    plugin as a `Codegen`: the build names it (`--backend`, or `backend =` in rydshift.toml,
    which has no default), finds it (`RYDSHIFT_PLUGIN`, else `rydshift-<name>` in
    `RYDSHIFT_PLUGIN_DIR`, else the one listed under the launcher's home), holds its capabilities to the driver's
    `rydshift_ir` and to rustc's targets, or to a target the driver makes of one of rustc's, and hands every session the plugin and what it can
    do (`RYDSHIFT_CAPABILITIES`); a session asks it to generate. The driver is built of no back
    end, which `tooling/cli/tests/back_ends.rs` holds it to.
  - `src/pipeline/`: the stages as types, each consumed to make the next:
    `Analyzed` (rustc's analysis) → `Classified` (what each item needs) → `Selected`
    (what is translated) → `Resolved` (the IR) → `Generated` (files).
    A module is named by the modules it is in and its own name; one declared inside an item, as
    a method, which no path names, is one segment of the module the item is in, `__rydshift_`
    and then each item between and the module itself (`resolve/declared.rs`).
  - `src/resolve/`: rustc's THIR to the IR. The only code that touches rustc. Every
    decision about what the Rust means is made here: which impl a call selects, what
    a pattern moves, what a closure or a future owns. Each type is resolved in the item whose
    parameters it names (`owners.rs`): an item's declaration in that item, whichever item asks
    for it (`declaring`), so a callee's bounds a call keeps are the callee's, while what cannot
    be translated in it stays charged to the item being resolved. A parameter is the item's
    whose generics hold its definition, and one the item has no parameter for is reported as a
    defect of the resolver rather than given an owner it may not have. Pattern move analysis
    peels IR scope wrappers before assigning every partial move to its local or synthetic temporary, and it treats
    the hidden local that owns a temporary like an ordinary local, so a pattern's partial moves
    identify exactly which parts its scope still drops. A never pattern remains an explicit
    pattern that cannot match. Standard constructors resolve to the same IR constructors used
    to build their values; the one-value `RangeFull` therefore matches unconditionally. A
    standard struct literal, such as a `Range` or an `Output`, evaluates its fields in the order
    they are written, as rustc does, and binds each to its place in the declared order the
    constructor takes, its base of a struct update read after them (`std_aggregate.rs`). The pinned
    compiler lowers an experimental guard-pattern node as
    irrefutable without evaluating its subpattern or condition, which resolution preserves.
    A standard `?`, including `ControlFlow`, becomes the compact try expression; a user-defined
    `Try` preserves rustc's desugared match and its selected `branch` and `from_residual` impl
    methods. Standard calls and standard function values share the same parsed `StdItem`, so a
    reified `std::process::id` forwards through the direct call path.
    Explicit `Freeze`, `Tuple`, `FusedIterator`, and `TrustedLen` bounds are retained as standard
    marker traits and hand generic code no runtime records; iterator specialization is still
    selected from rustc's impl facts and the iterator value carries its trusted-length behavior.
    Const arguments retain scalar and string literals directly, lower anonymous generic const
    expression bodies at their call sites, and build aggregate values from their parts, including
    references and the standard library's `mem::Assume` record. Concrete opaque types are revealed
    in the environment of the layout site that needs them, and wherever an obligation names one
    when it is selected. A coroutine coerced to the target
    runtime's future object may omit its suspended Rust generator layout for soft capacity
    growth; a hard use such as type identity receives the concrete layout known at its caller.
    Where the back end composes layouts, a composed type whose identity generic code reads is a
    template, rustc's hash of the type in its item's generics and the atoms it is built of; each
    crate tabulates rustc's identity of every instance its own monomorphization reaches, and the
    crate that builds the program hands the runtime every crate's (`layouts/identities.rs`).
    Iterator objects nested in a boxed `RefCell` preserve the cell's value and borrow flag, as
    counted cells do. `Layout::array` retains its checked `Result`. A module walk resolves only HIR
    free-item owners. A `PartialEq` proof also records whether `Eq` holds, or whether the caller
    hands that fact to generic code. A `Debug` proof likewise carries an iterator's trusted
    random-access marker, so standard-library specialization remains observable.
    A constructed value with a destructor records a layout site for what its `Drop` impl's
    record hands `drop`, so drop glue can preserve layout-dependent generic behavior.
    Associated items and body-owned definitions are reached through their owner
    instead. Precise closure captures contain fields and `Box` dereferences only: rustc stops a
    capture before an index, another dereference, a union field or a packed field.
    Whether a closure's clone makes it again is decided where the closure is made, in that
    item's environment: a closure of a generic function is not `Clone` of a type parameter the
    function does not bound by `Clone`, whatever it is instantiated with.
    Each body records the trait objects of the crate's traits its values hold, and those a part
    of one or a method of its trait reaches, with the proofs at each object of the bounds each
    method declares of its own, or none where one does not hold and the method's entry in the
    vtable is vacant (`body/objects.rs`): a back end that crosses an object to code holding its
    trait's parameters otherwise hands them to the original's methods.
    Each body records, too, the proof of each bound of an associated type generic over
    parameters of its own whose own associated type its values are of, as
    `<C::Span<V> as Described>::Part` (`body/erased.rs`): a back end that holds such a value as
    the witness of the bound gives it reads that witness through the proof.
    A call of `RangeBounds::contains` hands the `PartialOrd` of the end with the item and of
    the item with the end, then the `PartialEq` each is bound by: an impl's own `contains` takes
    every record the trait's declares.
    `classify/` runs first, before
    anything is resolved: it reads each item's needs (`rydshift_ir`'s `need.rs`) off rustc's
    types and THIR. Selection tells the resolver which needs the back end expresses
    (`host::Reach`, from its `Capabilities`), and a call of the standard library with one of
    those is resolved as any other is (`calls/mod.rs`). A function pointer handed to the standard
    library where it takes a callable is marked as the function it holds (`calls/pointers.rs`), one
    behind any number of borrows too. A `&mut` of any other callable, or of another borrow of one,
    is handed there as a shared borrow of the callable itself, which the library only calls
    (`calls/struct_callables.rs`), and
    a call of a method of a trait of the crate's on a trait object is handed, after the method's
    own proofs, those of its trait's function-trait bounds (`calls/proofs.rs`). A standard
    `FromIterator` proof keeps
    the bounds of non-collection outputs and records the element-growth layout for vectors,
    boxed slices and cows of slices. A call into an option or a result of what the standard
    library builds no collection of keeps the impl of what it holds, selected for the item
    gathered, as `collect` is proved for its iterator (`calls/std_methods.rs`). A borrowed set operator likewise records the construction
    proofs and layout of the owned set it returns (`body/proofs/collections.rs`). Each proof
    records the selecting item's overflow decision, so a standard operator record does not
    infer one decision for a whole module. A proof is made once in the crate for what it is
    made of, wherever it is asked for (`body/proofs/proved.rs`): a bound of concrete types that
    no item's own bounds prove is one proof for every item of the same overflow decision, and
    what fails where a layout site made in it is settled fails each item that reaches it
    (`body/proofs/store.rs`). A proof whose making reported a failure is not kept, so each place
    that asks for it reports the failure too. Library calls include the checked and
    unchecked UTF-8 constructors and exact mutable chunks, whose target operation preserves a
    vector's buffer or a slice's in-place windows. A processor spin hint resolves to an empty
    target operation because Rust assigns it no semantic effect. Layout queries record a hard layout
    demand at their call, and a trait-object coercion records the concrete layout that becomes
    its dynamic size and alignment. `thread_local.rs` reads a
    `thread_local!`: the constant of its `LocalKey` is one `ConstantKind::ThreadLocal`, which
    says whether the initializer is a `const { .. }` (the expansion's constant, not its
    function), valued by the item the standard library's expansion writes the initializer into, each
    use of it a read of that constant; the rest of the expansion is no item of the IR and
    is not classified, and the key holds state. `types/projected.rs` finds the projections a
    type's fields name by resolving them once, quietly, in its own typing environment, and
    names the type at each of them, normalized where it is named; a standard adapter a type
    holds at a parameter it does not bound by `Iterator` yields that parameter's item, and an
    opaque type nested in a standard adapter is revealed before its item and owned types are
    resolved (`types/std_adt.rs`). Counted-pointer trait-object coercions traverse both strong and
    weak pointers, preserving whether the allocation is held by `Rc` or `Weak`.
`items/traits.rs` records whether an associated type requires
    `Self: Sized`, so object back ends omit it from the vtable, and instantiates one an impl
    omits from its trait's default and selects the proofs of the default's bounds, a default
    generic over parameters of its own with those moved past the impl's, each named as the
    associated type's (`Resolver::following`), normalized where its bounds are proved. The
    bounds of a value of an associated type, written or taken by default, are proved in the
    impl's environment with what the type declares of its own parameters, their implicit `Sized`
    among it (`Resolver::associated_value_env`), as rustc checks them, each handed past the impl's bounds
    (`body/proofs/associated_own.rs`), and a use of the type proves those at the arguments it
    gives them. An impl's
    trait-bound proof list retains an empty place for each concrete bound that needs no
    dictionary, so it remains aligned with the trait declaration. A direct call of a trait impl
    records the layouts needed by its impl record first, then its selected function and the
    trait method's requirements, so both back ends can hand each generated layer its part. A
    requirement that an impl method writes using both its specialized trait arguments and its
    own parameters is rebased to the trait declaration's arguments; the call can then compute
    the whole projected layout from its concrete `Self` and method arguments.
    `expr/coercions.rs` unsizes
    trait objects, iterator objects among them, through every pointer and struct rustc does,
    including an upcast from a user trait object with `Iterator` as a supertrait; the shared
    pointers, cells and locks preserve the source allocation, and an object in a
    `ManuallyDrop` drops nothing.
    `calls/` builds a few library functions of others it already has: `type_name` of a type
    named in full is its name, a pin's `map_unchecked` is the pin of what its closure gives of
    the pin's reference, whose call hands a tracked closure the line `core::pin` calls it on,
    and `ManuallyDrop::drop` and `take` read the slot's value out, the first then dropping it.
    A dereference of a pin of a pointer other than a reference or a box, and its `as_ref` and
    `as_mut`, is the pointer's own `Deref` or `DerefMut` (`calls/pinned_pointers.rs`), and
    `Rc::pin` and `Arc::pin` are `new`.
    An impl of nightly `Iterator::try_fold` is the one standard generic
    method whose `Try` bound is represented by the iterator runtimes instead of a trait record:
    `generics.rs` omits that bound and its `Output` equality, and `types/mod.rs` normalizes the
    equality's use to the accumulator type. Other uses of `Try` remain unsupported.
    An unnormalized projection of an adapter at a type with no applicable
    trait impl is `Never`: no translated value can be obtained at that associated type, though the enclosing type can be
    named in an unconstructed position.
    `deferred.rs` keeps what cannot be
    translated in a dependency with the item it is in. `host/` reads each platform's attribute, `#[rydshift_tool::web(..)]` and
    `#[rydshift_tool::apple(..)]` (`attribute/`: every attribute of the crate once, whether its
    item is used or not, and a vocabulary per platform), checks that the back end reaches the
    platform where a binding is used (`Reach`, from its `Capabilities`), and for each platform
    (`web/`, `apple/`) works out how each value crosses between its Rust representation and
    the platform's (`conversion.rs`) and makes a binding's body and calls the operation
    (`call.rs`). A Rust `char` crosses as exactly one Unicode scalar, checked when the platform
    gives it. An Apple binding is named as Swift names it, its labels apart; one of the main
    actor takes `MainThread` unless it is on a value of a class of the main actor, which is not
    `Send`, so only the main thread holds one, and one newer than the runtime's baseline takes a
    token whose availability covers it. A `Box<dyn FnMut(..)>` it takes is a closure the platform
    calls, whose `callback` says when: during the call, later on the main thread (a binding of
    the main actor's), or hopped there from another (`apple/conversion.rs`). Classification skips a platform type's fields
    and a binding's body: neither is translated.
