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
`rydshift-driver`, which the launcher runs.
  - `src/driver/`: the command line (`build`, `compile`, `package`) in `mod.rs`; the build
    of a package in `build.rs`; the cargo wrapper mode, which tells a crate of the package
    from a dependency, in `wrapper.rs`, and the rustc callbacks that run the compiler after
    analysis in `callbacks.rs`. `dependencies.rs` generates what the package reaches of its
    dependencies once it is analysed; `registry.rs` reads the registry of published
    translations (`registry.toml`, beside the crate's manifest) and `packaging.rs` finishes a
    `package` build; `freshness.rs` clears the
    analysis when the compiler or the build's configuration changes. `island/` builds a
    crate's island: `build.rs` is the second cargo run and the checks on what it produced,
    `session.rs` the rustc session inside it, whose file loader writes the exports into the
    source as it is read, `file.rs` the package written around a file `compile` is given.
    `link.rs` keeps each crate's IR for the crates that link it and finds it for one, and
    keeps what each crate of the package reaches of its dependencies. `back_end.rs` is the
    plugin as a `Codegen`: the build names it (`--backend`, or `backend =` in rydshift.toml,
    which has no default), finds it (`RYDSHIFT_PLUGIN`, else `rydshift-<name>` in
    `RYDSHIFT_PLUGIN_DIR`, else the one listed under the launcher's home), holds its capabilities to the driver's
    `rydshift_ir` and to rustc's targets, and hands every session the plugin and what it can
    do (`RYDSHIFT_CAPABILITIES`); a session asks it to generate. The driver is built of no back
    end, which `tooling/tests/back_ends.rs` holds it to.
  - `src/pipeline.rs`: the stages as types, each consumed to make the next:
    `Analyzed` (rustc's analysis) → `Classified` (what each item needs) → `Selected`
    (what is translated) → `Resolved` (the IR) → `Generated` (files).
  - `src/resolve/`: rustc's THIR to the IR. The only code that touches rustc. Every
    decision about what the Rust means is made here: which impl a call selects, what
    a pattern moves, what a closure or a future owns. Pattern move analysis peels IR scope
    wrappers before assigning every partial move to its local or synthetic temporary, and it treats
    the hidden local that owns a temporary like an ordinary local, so a pattern's partial moves
    identify exactly which parts its scope still drops. A never pattern remains an explicit
    pattern that cannot match. The pinned compiler lowers an experimental guard-pattern node as
    irrefutable without evaluating its subpattern or condition, which resolution preserves.
    A standard `?`, including `ControlFlow`, becomes the compact try expression; a user-defined
    `Try` preserves rustc's desugared match and its selected `branch` and `from_residual` impl
    methods. Standard calls and standard function values share the same parsed `StdItem`, so a
    reified `std::process::id` forwards through the direct call path.
    Explicit `Freeze`, `Tuple`, `FusedIterator`, and `TrustedLen` bounds are retained as standard
    marker traits and hand generic code no runtime records; iterator specialization is still
    selected from rustc's impl facts and the iterator value carries its trusted-length behavior.
    Const arguments retain scalar and string literals directly and build aggregate values from
    their parts, including the standard library's `mem::Assume` record. A module walk resolves only HIR
    free-item owners. A `PartialEq` proof also records whether `Eq` holds, or whether the caller
    hands that fact to generic code. A `Debug` proof likewise carries an iterator's trusted
    random-access marker, so standard-library specialization remains observable.
    A constructed value with a destructor records a layout site for what its `Drop` impl's
    record hands `drop`, so drop glue can preserve layout-dependent generic behavior.
    Associated items and body-owned definitions are reached through their owner
    instead. Precise closure captures contain fields and `Box` dereferences only: rustc stops a
    capture before an index, another dereference, a union field or a packed field.
    `classify/` runs first, before
    anything is resolved: it reads each item's needs (`rydshift_ir`'s `need.rs`) off rustc's
    types and THIR. Selection tells the resolver which needs the back end expresses
    (`host::Reach`, from its `Capabilities`), and a call of the standard library with one of
    those is resolved as any other is (`calls/mod.rs`). Library calls include the checked and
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
    omits from its trait's default and selects the proofs of the default's bounds; an impl's
    trait-bound proof list retains an empty place for each concrete bound that needs no
    dictionary, so it remains aligned with the trait declaration. A direct call of a trait impl
    records the layouts needed by its impl record first, then its selected function and the
    trait method's requirements, so both back ends can hand each generated layer its part.
    `expr/coercions.rs` retains
    iterator objects in boxes, pins, references, `Rc`, and `Rc<RefCell<_>>`, including an
    upcast from a user trait object with `Iterator` as a supertrait; the latter two preserve
    the source allocation.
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
