# Rydshift

Rydshift compiles Rust to other languages. It is a rustc driver: it runs inside the
compiler, reads each body's THIR after analysis, resolves it to an IR of its own,
and a back end, a plugin the driver runs in a process of its own, turns that IR into an
output language: TypeScript, through an oxc AST, is the one in this repository. The generated code
must behave exactly like the Rust source; anything that cannot be translated
exactly is an error at its span. The design is in `docs/whitepaper.md`.

## JavaScript tooling

The runtime's tests run on Vitest and bundles are built with Vite. Both come from the
workspace's packages and run through `pixi run` (`pixi run test:mirror`, `tooling/measure/`).
New tests are Vitest tests.

Deno, from the pixi environment, still installs the workspace's packages
(`pixi run deno install`), runs the TypeScript compiler for `build:mirror`, and runs generated
code in the parity suite and the vanilla playground.

## Project structure

- `cargo_rydshift/`: `cargo rydshift`, the launcher, on a stable toolchain. It installs the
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
- `rydshift_driver/`: the compiler, a rustc driver and a pipeline of stages. Its binary is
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
      which has no default), finds it (`RYDSHIFT_PLUGIN`, or the one listed under the launcher's
      home), holds its capabilities to the driver's
      `rydshift_ir` and to rustc's targets, and hands every session the plugin and what it can
      do (`RYDSHIFT_CAPABILITIES`); a session asks it to generate. The driver is built of no back
      end, which `tooling/tests/back_ends.rs` holds it to.
    - `src/pipeline.rs`: the stages as types, each consumed to make the next:
      `Analyzed` (rustc's analysis) → `Classified` (what each item needs) → `Selected`
      (what is translated) → `Resolved` (the IR) → `Generated` (files).
    - `src/resolve/`: rustc's THIR to the IR. The only code that touches rustc. Every
      decision about what the Rust means is made here: which impl a call selects, what
      a pattern moves, what a closure or a future owns. `classify/` runs first, before
      anything is resolved: it reads each item's needs (`rydshift_ir`'s `need.rs`) off rustc's
      types and THIR. Selection tells the resolver which needs the back end expresses
      (`host::Reach`, from its `Capabilities`), and a call of the standard library with one of
      those is resolved as any other is (`calls/mod.rs`). `thread_local.rs` reads a
      `thread_local!`: the constant of its `LocalKey` is one `ConstantKind::ThreadLocal`,
      valued by the item the standard library's expansion writes the initializer into, each
      use of it a read of that constant; the rest of the expansion is no item of the IR and
      is not classified, and the key holds state. `deferred.rs` keeps what cannot be
      translated in a dependency with the item it is in. `host/` reads each platform's attribute, `#[rydshift_tool::web(..)]` and
      `#[rydshift_tool::apple(..)]` (`attribute/`: every attribute of the crate once, whether its
      item is used or not, and a vocabulary per platform), checks that the back end reaches the
      platform where a binding is used (`Reach`, from its `Capabilities`), and for each platform
      (`web/`, `apple/`) works out how each value crosses between its Rust representation and
      the platform's (`conversion.rs`) and makes a binding's body and calls the operation
      (`call.rs`). An Apple binding is named as Swift names it, its labels apart; one of the main
      actor takes `MainThread` unless it is on a value of a class of the main actor, which is not
      `Send`, so only the main thread holds one, and one newer than the runtime's baseline takes a
      token whose availability covers it. A `Box<dyn FnMut(..)>` it takes is a closure the platform
      calls, whose `callback` says when: during the call, later on the main thread (a binding of
      the main actor's), or hopped there from another (`apple/conversion.rs`). Classification skips a platform type's fields
      and a binding's body: neither is translated.
- `rydshift_ir/`: the Rydshift IR, the contract a back end implements, and island selection.
  Every site that may panic carries where Rust reports the panic (`symbol.rs`: `PanicLocation`,
  `CallerLocation`, `Crate::source_files`; `Call::caller` where the callee is `#[track_caller]`,
  and the `caller` of a checked operator or index), which the driver computes as rustc's
  `span_as_caller_location` does (`resolve/spans.rs`).
  Stable Rust: it knows neither rustc nor any output language, and depends on `serde` and on
  the text of `mirror/island`'s sources.
    - `src/`: the IR at the crate's root. Owned data, independent of rustc and of any output
      language. `std_item/` holds the std library's items as enums, one file per family;
      `std_item/ownership.rs` says what each can drop inside the library. `host/` is what the
      platforms provide, a module per platform (`web.rs`, `swift.rs`): `HostCall` and `HostType`
      are an enum of them, and each back end matches its own.
    - `src/backend.rs`: `Codegen`, the trait an output language implements: what it can
      express, the files it transpiles each crate to, and `Capabilities`: the needs its language
      expresses and what it does with the rest, and the platforms whose bindings it reaches
      (`hosts`). A back end with islands describes the targets
      rustc compiles them for and how (`IslandHost`, `IslandTarget`: the triple, its pointer
      width, which the driver holds to rustc's, whether the standard library is built, and the
      crate type, flags and file of a library's island and a binary's), says where in the
      output the island goes (`GeneratedCrate::island_file`), and checks a built island before it is
      kept (`Codegen::check_island`).
    - `src/island/`: what classification reports and what is selected from it, given what
      a back end expresses. `home.rs` is where the IR has an island function compiled.
      `select/` decides which items are set aside and which of them an export reaches
      (`kept.rs`: the types whose values stay in the island; `build.rs`: what the island's
      build is told); `shim.rs` writes the exports as Rust, and the codec of each struct and
      enum that crosses; `manifest.rs` is what the analysis hands the island's build.
    - `src/plugin/`: the contract between the driver and a back end: one request on the
      plugin's standard input and one answer on its standard output, each JSON, with the
      build's options (`Islands`); `serve` is a plugin's `main`. A crate crosses without the
      crates it links (`Crate::unlink`), which the plugin reads from where each was kept
      (`Crate::relink`), so a link file is never written twice. A plugin is built against one
      `rydshift_ir` (`IR_VERSION`), and the driver runs only one built against its own.
      `conformance.rs` is what a plugin tells the conformance runner of its output.
    - `src/link.rs`: what a crate hands the crates that link it: its modules and items, where
      its spans are, the key of each item (rustc's hash of its path), what cannot be
      translated in it, where its generated code is and how its island is built.
    - `src/translation/`: the translation decisions a build configures, read once into typed
      `Settings`.
- `rydshift_typescript/`: the TypeScript back end, and its plugin, `rydshift-typescript`
  (`main.rs`). The only code that touches oxc or knows what `@rydshift/mirror` exports
  (`runtime/`). `island/wasm.rs` reads what a built
  WebAssembly island declares, and `island/check.rs` checks it. `calls/` generates std calls
  by family, `drops/` drop glue and live flags, `js/` the oxc AST builders, `host/` the
  platform's operations and the conversions around them (`callback.rs`: a closure the
  platform calls). `conformance/` answers the conformance runner (`rydshift-typescript
  conformance <command>`): how its output is laid out and named, which strategies a suite is
  built with again, the runtime's build, the type-check, a run of an entry under Deno through
  `conformance/driver.ts`, and whether a build with islands generated the same files.
- `rydshift_swift/`: the Swift back end, and its plugin, `rydshift-swift` (`main.rs`). The
  only code that knows what generated Swift looks like or what `RydshiftMirror` declares
  (`runtime.rs`). `swift/` is its syntax tree and printer; `body/` lowers a function's body,
  each expression as a value or into where its value goes (`Dest`), Rust's expression blocks,
  `if`s, `match`es and loops becoming Swift statements, and what an expression statement declares
  a `do` of its own, as its temporaries end with it (Swift type-checks a scope of many locals in
  quadratic time); `calls/` generates std calls by family.
  Rust's `crate::a::b` is Swift's `crate.a.b`: each module is a caseless enum its file declares
  in its parent, so nested modules' files are named by their path joined with dots, since a
  Swift module rejects two files of one name, and each module above one generated is generated,
  empty where nothing of it is reached; an item of a module whose name an earlier one of it has,
  as two declared in the bodies of different functions may, takes the first numbered form of its
  name none of the module's has (`index.rs`). Each crate is a Swift module of its own: a
  dependency's files are under `deps/<directory>/`, its module named for the directory
  (`paths.rs`), and a file imports the module of each crate it names (`index.rs`); the conformance
  check compiles each dependency before the library, each after those it imports
  (`conformance/dependencies.rs`). A library packaged with `rydshift package` is a SwiftPM package
  (`package.rs`: a `Package.swift` of one static library, on the runtime's package by its registry
  identity, `rydshift.mirror`, and the runtime's platforms), whose module is named for its registry
  name (`Rydshift_<name>`, `paths.rs`'s `package_module`), which code importing a published crate
  imports, and which the check compiles from each `--package` it is handed. A struct is a Swift struct, and an enum a Swift enum whose
  variants' fields are reached through its accessors (`_Variant_field`, and
  `_variant` and `_discriminant` of a value, `items/adts.rs`). An impl of no trait extends its
  type. A shared reference is the value it refers to, and a `&mut` of a place the runtime's
  `MutRef`, which reads and writes the place through closures that capture its variable
  (`body/references.rs`). A trait is a protocol whose `Value` is its `Self` and whose methods
  are static requirements taking the receiver first: the crate's own (`items/traits.rs`, its
  default methods an extension of the protocol, in which the witness of the trait's own bound
  is `Self`, and which drops a value of `Self` through the witness's `_dropValue`, a requirement
  of every trait with a default, which a trait object's witness meets too), and the standard library's the runtime's (`DebugWitness`, `PartialOrdWitness`,
  and an operator's `AddWitness`, of what it takes on its right and gives, `ops/Operators.swift`,
  a compound assignment's the `AddAssigning` of its operator; a conversion's `FromWitness`,
  `IntoWitness` and `FromStrWitness`, `convert/`; a view's `AsRefWitness`, `BorrowWitness` and
  `DerefWitness`, `borrow/Views.swift`; and `IntoIteratorWitness`, `FromIteratorWitness`,
  `SumWitness` and their kin, `iter/Iterables.swift` and `iter/Accumulations.swift`, each chosen
  in `witnesses/conversions.rs`). Each type parameter and associated
  type of a trait is an associated type of its protocol, and so is the witness of each bound the
  trait or an associated type declares that is no marker (`Bound<index>`, `<Name>Bound<index>`,
  `witnesses/associated.rs`), which each impl's witness names from the impl's proofs, so a
  supertrait a bound hands on is reached through them (`Witness0.Bound2`); a value of an
  associated type is dropped by its witness's `_drop<Name>`, and an associated constant is a
  static function of each witness, evaluated where it is read. A `dyn Trait` of the crate's is
  the struct `Dyn_<Trait>` beside its protocol (`items/objects/`), of a closure per method that
  calls the impl's witness on the value it was made of, the objects of its supertraits, and the
  glue of what it holds, which its drop runs, the `fmt` of a `Display` or `Debug` supertrait,
  and one of the standard library's trait is the runtime's (`DynDisplay`, `DynError`, `DynAuto`,
  `items/objects/standard.rs`, a `dyn Any` the runtime's `DynAny`, which an `Any` supertrait is
  held as and downcasts by the identity of its type, `items/objects/any.rs`, and a `dyn Iterator`
  the runtime's `Iter` of its items); one held in the last field of a struct of the crate's makes
  the struct again around it (`items/objects/fields.rs`),
  and a `self: Box<Self>` method handed the box it was made of; it is generic at the trait's
  associated types the object fixes, and its `Witness` is the impl generic code is handed. An `Rc`
  of one (`Rc<dyn T>`, `Rc<RefCell<dyn T>>`) is the runtime's `unsized`, which shares the counts
  of the allocation it was made of and the borrows of its cell (`lang/Unsized.swift`). A const
  parameter is none of Swift's: a type keeps none, and a function of a module or of a type's own
  impl is handed the value of each of its impl's and its own after its witnesses
  (`items/consts.rs`), then the layout of each a sort in it reads (`layouts.rs`, `layout<index>`),
  which a call passes from its const arguments and its site. A layout is a type too
  (`SortLayout.Named`, of the runtime's `TypeLayoutKind`), and a trait impl's witness is generic at
  each one its record is handed, which a proof's site gives, and at the drop glue of each type
  parameter whose values it may drop (`DropGlue`, `drops/glues.rs`), as a protocol's requirement
  takes no more than its own, and at a type of each const parameter of its impl (`ConstValue`,
  a caseless enum of the module per constant a proof names, `items/consts.rs`); a destructor's is
  refused. A trait method's own type parameters whose values it may drop are handed their drops
  after its witnesses, by requirement, impl and default alike (`generics/methods.rs`), generic code
  asks an `Ord` it is handed for its `maxDropping`, `minDropping` and `clampDropping`, handed the
  glue of what they drop, as an iterator's `max` and `min` of items with glue do, a bound by
  `IntoIterator` drops what it makes through `_dropIntoIter` (`GluedIterable` for an iterator of
  the crate's), and an impl that takes a runtime object where its trait takes a `&mut` of a type
  parameter meets the requirement with an overload that reads the `MutRef` (`items/lent.rs`).
  A function generic code is handed as a value is a closure that hands it what the call chose
  (`generics/values.rs`), and an inherent impl at given types extends the type
  (`items/inherent.rs`). `PhantomData`'s `Debug` writes the name of the type
  it marks, which a caseless enum of the module gives (`witnesses/names.rs`).
  A trait impl is its witness, a caseless enum named for the impl (`impl_<index>`) that
  conforms to the protocol, generic at the impl's type parameters and the witnesses of its
  bounds (`items/impls.rs`), whose methods are named as the protocol names them
  (`partialCmp`). Generic code is handed the witness of each bound on a type parameter or a
  projection that is no marker, as a bound on any other type is proved where it is written
  (`generics.rs`'s `witnessed`): a type parameter `Witness<index>` that conforms to the bound's protocol,
  whose `Value` is the bound's type, and a parameter of its metatype after the function's own,
  which a call passes the witness its proof selects (`witnesses/`): the crate's impl's, at
  the proof's types and nested proofs, or the runtime's, a generic one at the witnesses its
  nested proofs select (`Vec<Swift.Int32>.Debug<Integer<Swift.Int32>.Debug>`). A tuple's are
  structs over a type pack of its fields' witnesses (`lang/Tuples.swift`: `TupleDebug`,
  `TuplePartialOrd`), since a Swift enum cannot declare one, and an `Option`'s the runtime's
  `Option<T>`. A `for` loop (`body/loops/`) is Swift's own over an array's or a vector's
  elements, a loop over the integers of a range the runtime's `Integer` steps, or one over what
  an iterator's `next` gives: the impl's of an iterator of the crate's or a bound's, and
  otherwise the runtime's. One over values with glue (`loops/owned.rs`) steps an iterator the
  loop owns, which its scope drops once the loop ends, as a panic unwinds and on each way out,
  and each item is owned by the body it runs. What a parameter's, a closure parameter's or a
  loop item's pattern binds is owned inside what owns the parameter, so it is dropped before what
  the pattern leaves of it (`owned.rs`'s `owning_layers`). Every iterator of the standard library is the runtime's `Iter` of its
  items (`Peekable` its own class, and an integer range the runtime's `RustRange`, and `start..`
  its `RustRangeFrom`, which steps on as the crate checks overflow, each its own iterator), an
  object, so a `&mut` of one is the iterator; a range of anything else is a value of the
  runtime's that holds its ends (`ValueRange`, `ValueRangeInclusive`, `ValueRangeFrom`), and
  `..end`, `..=end` and `..` are `RustRangeTo`, `RustRangeToInclusive` and `RustRangeFull`
  (`ops/RangeValues.swift`, `ops/RangeTo.swift`), each with the impls Rust derives for it, which
  index slices, vectors and text, drain them and bound a B-tree's `range` as Rust's do
  (`calls/ranges.rs`, `calls/indexing/ranges.rs`, `calls/trees/range.rs`); each adapter and consumer is a
  method of it (`calls/iterators/`). An iterator of the crate's, or one a bound hands in, is
  stepped by its witness of the runtime's `IteratorWitness` where the standard library holds it
  (`Stepped`, and `Borrowed` behind a `&mut`), a crate impl's witness an `IteratorImplWitness`,
  whose `_dropItem` and `_dropValue` let Rust's default `nth`, `count` and `last` drop what they
  pass over and the iterator they take, the holders forwarding `count`, `last`, `fold`,
  `try_fold` and `for_each` to it, so the runtime's consumers call an impl's own where Rust's do,
  a `&mut` of a standard one that a method takes by
  value is the runtime's `ByRef`, as Rust's `impl Iterator for &mut I`, and what is only
  `IntoIterator` is made one as its impl makes it (`receivers.rs`); `collect`, `sum` and `product` gather into the standard
  library's types (`collect.rs`). A standard iterator's `Clone` is the runtime's witness of the
  class its Rust type makes it (`witnesses/iterators.rs`, the runtime's `iter/Clones.swift`), at
  the witnesses of what its impl's bounds clone, each iterator it adapts held as an `Iter` of its
  items, which `IterClone` narrows to the class it is; a closure it calls is itself where it holds
  nothing a clone copies, and is refused otherwise. `cycle` is the runtime's `CycleIter`, which
  runs the iterator, then clone after clone of the one it cloned as it was made. An iterator of
  items with glue is made with their drop (`Iter.dropping`), which the runtime's methods run
  wherever Rust's drop an item they pass over, reject or replace, and an owning one runs on what
  it still holds as it drops; each adapter's drop
  is what it adapts', and a method that consumes an iterator with glue drops it once it is done,
  and as it panics (`calls/iterators/mod.rs`). A shared borrow of a slice is a Swift
  `ArraySlice` of what it borrows, which counts from where it begins, so the runtime's `Slices`
  reads it by position and slices it at a range as Rust's `Index` checks one
  (`calls/indexing.rs`); a mutable one is the runtime's `MutSlice`, a window of the vector, the
  array place or the slice it borrows, which it reads and writes in place (`slice/MutSlice.swift`,
  `body/references.rs`), and which a sort is handed as the elements it views, sorted by the
  runtime's `Sorts` by the layout of what they are (`calls/sorts.rs`); a slice pattern tests its
  length and reads its elements by position, its rest a slice of the same kind
  (`patterns/slices.rs`). A `&mut` of a value that is not changed in place
  is formatted, compared and hashed by its value's impls, through the runtime's `MutRef`'s
  witnesses. A type's drop glue (`drops/`) is its `_drop`
  for a struct or an enum (`drops/adts.rs`), its destructor then its fields, a generic type's
  handed the drop glue of each type parameter, as generic code is, which it hands its destructor, and each part's for a tuple, an array
  or a collection, the rest running as a panic unwinds once one panics; a type of the standard
  library's is classed by what it holds (`drops/standard.rs`), and a standard function that drops
  a value with glue inside the library is refused, but for an unwrap or an expect of a `Result`,
  handed the drop of the part it gives up as it panics, `vec![value; n]`, which drops the
  value where no element takes it and the clones made so far as a clone panics, a vector's
  `truncate`, `clear`, `retain`, `dedup` and their kin, `resize` and `drain`, handed the drop of
  its elements, which drop what they remove as they remove it, as Rust's do, a tuple's clone,
  which drops the clones it made, last first, as a later one panics (`calls/clone.rs`), the methods of
  an iterator that drops its items itself, those of a B-tree, a deque or a heap that drop what
  it holds, each where Rust's does, and those of a hash map or set that drop what it holds, handed the runtime's `EntryDrops` of its keys and values (`calls/hash_drops.rs`), which
  drop them where hashbrown's do: an insert the key it is given where an equal one is held, and
  the value then the key as a hash or a comparison panics; a removal the key it held; an entry
  the key it is given where it is occupied, and a vacant one its key as it drops or as its value
  panics as it is made; a `clear`, a `retain` and a drain's iterator what they remove, the rest
  undropped once one panics; a `reserve`'s rehash in place what a hash that panics leaves
  unplaced; an `extend`, and a map gathered from an iterator, the value an equal key held and the
  iterator once it is done. A hash map's or set's drop is its state's, then its entries' in the
  order it iterates, the rest undropped once one panics, as hashbrown's. An entry's
  `Occupied` and `Vacant` are the entry itself, which a pattern tells apart (`isOccupied`), and
  their methods the runtime entry's (`calls/entries.rs`). `?` reads the shape of what it is
  applied to from its type, a `Result`, an `Option` or a `Poll` of either, and gives back the
  residual the function returns (`body/coercions/tries.rs`). A local with glue
  (`body/owned.rs`) owns what follows it in its scope: a `do throws(Panic)` whose `catch` drops
  it through the runtime's `Panics.unwinding`, after which it is dropped where the scope ends,
  and a `return`, `break` or `continue` drops it before it leaves. A local that may move out has
  a flag, read through `Live.holds` so Swift does not warn of a drop a move left unreachable on
  one path. A local a part of which moves out on its own has a flag of each such part with glue,
  cleared where it moves, and drops what it still holds part by part, of the variant it is where
  it is an enum (`body/parts.rs`); what a
  pattern binds with glue is owned by the code it guards, and one that takes apart a temporary
  is refused where it leaves a part with glue behind (`patterns/left.rs`). A function of a module
  or of a type's own impl is handed, after its witnesses, the drop glue of each type parameter
  whose values it may drop, as a witness is: a type parameter of the runtime's `DropGlue`
  (`DropT: DropGlue`, `DropT.Value == T`) and its metatype (`_ dropT: DropT.Type`), which its drops
  call (`DropT.drop(value)`), so it can hand its own glue on to a witness it names; and so is a
  destructor, by its type's `_drop`. In a trait's default, `Self` drops through the trait's glue
  enum beside its protocol (`<Trait>_Glue<Self>`, which calls the witness's `_dropValue`); any
  other trait's method is handed none, and a parameter of a protocol of Swift's needs none. It is
  handed the same for what each bound by `Iterator` or `Future` of a type parameter gives
  (`DropItem0`, `DropOutput1`, `drops/projected.rs`), which a call makes of the type its proof's
  impl gives, or hands on from its own; where the type the bound is of is known, what it gives is
  dropped as that type. A type's glue as a type is `drop_glue_type` (`drops/glues.rs`): a type
  parameter's, the runtime's `NoGlue`, or a glue enum of the module. A `&mut` of an object of the
  runtime's handed to generic code is a `MutRef` whose writes the object takes in place
  (`replace(with:)`), as an assignment through one does. A temporary with glue is
  held in an optional declared before the scope it names, whose code is a `do` that drops those
  made so far as a panic unwinds; they are dropped in reverse once the scope ends, and a jump
  out of it drops those of the scopes it leaves (`body/temporaries.rs`); one a `let` extends is
  owned by the `let`'s scope from where it is made, one whose parts move out drops the rest part
  by part, and those of an `if` live through its `then` and are dropped before its `else`
  (`body/branches.rs`). A local with glue declared without its value is an optional whose flag
  starts false. A deref pattern runs its `deref` once the tests before it hold
  (`patterns/derefs.rs`). An assignment to a place
  with glue drops what the place still holds, then writes it, which a destructor that panics
  writes too as it unwinds, and the value made for it drops where a panic finds the place; a local or a part of one that moved out holds its value again once
  written (`body/reassigned.rs`). A struct whose `Drop` impl has a bound that hands a witness
  keeps its destructor, a closure made where the value is, from the proofs the IR records there,
  that calls the impl's witness (`_destructor`, `drops/kept.rs`); an enum's is refused. A bound
  by `FromStr`, `TryFrom` or `TryInto` hands the drop of the error it gives through its witness
  (`_dropErr`, `_dropError`). What is not generated yet (a trait's method handed a temporary
  with glue, and a closure with glue the standard library would call) is an error at its span.
  A closure that owns a value with
  glue, and a `dyn Fn…`, is the runtime's `Owning`, generic at what it takes and gives
  (`lang/Owning.swift`: Swift does not compile a closure that throws `Panic` held as a value of a
  generic type): its drop drops each capture it still holds, under a flag a move in its body
  clears, and a call that consumes it drops what it still holds once the call ends
  (`body/closures.rs`); a box of, or a reference to, a function coerced to a `dyn Fn…` wraps it in
  one with nothing to drop (`body/coercions.rs`). A type parameter bound by `Fn…` that may need
  drop is an `Owning` too (`generics/callables.rs`), which the callee owns and drops: a call hands
  a closure with glue as itself, and any other, or a borrow of one, as an `Owning` with nothing to
  drop that calls it (`generics/handed.rs`). A closure whose clone copies what it holds is an
  `Owning` too, made by a local function of its captures, which its clone (`OwningClone`) calls
  with their clones and a copy of it with them as they are (`body/closures/remade.rs`); a call
  reads it in its place. An iterator of the standard library's holds one it
  is handed (`Iter.holding`) and drops it after what it adapts, as Rust's adapters do, and a
  consumer or a sort drops it once it ends (`calls/iterators/owning.rs`). Operands evaluated
  before one that leaves early are held in optionals the jump drops (`body/operands.rs`). A value
  the standard library takes as `impl RangeBounds` that is no range of the runtime's is its
  `RangeView`, asked its ends as Rust's are and dropped once they are checked, as `slice::range`
  drops what it takes (`ops/RangeView.swift`). An adapter Rust's `Clone` clones the closure of
  keeps a closure its clone makes again as its `Owning`, so its clone makes the closure again too. A function of the crate's taken as a value is
  the function, a method of a trait the member of the witness its proof selects
  (`calls/functions.rs`), and a constructor a closure that builds the variant (`body/adts.rs`). Every function and closure throws a `Panic`, and integer arithmetic that Rust checks is the runtime's `Integer<T>`.
  An async block or `async fn` is the runtime's `Future.stepping` of its body (`body/suspend.rs`),
  which drops what the block took once the body ends; the body lowers as any does, with a
  `Suspend` where it yields, and is split there into steps (`body/resume/`): each suspension
  stores the closure the next poll runs, what follows a construct that holds one is a local
  function, a loop that holds one runs its iterations without recursing, and a `do` that holds one
  runs its body and its catch as functions every step inside it enters again, so the drop of a
  suspended future (`Panic.droppedFuture`) unwinds through the scopes it stopped in, their
  `catch` handing on a destructor's panic (`Panics.unwound`). The body's locals are the closures'
  captures, and one declared before it is given a value an optional every read unwraps
  (`resume/deferred.rs`), as Swift refuses to capture one not yet given a value. A future of the
  crate's is polled through its `FutureWitness` (`calls/futures.rs`), and a `dyn Future` is the
  runtime's future of what it gives, a box of the crate's future coerced to one boxed again around
  the runtime's `Future.polling` of it (`body/coercions.rs`).
  A numeric type's method is the member of the runtime's `Integer<T>` or `Floating<T>` that Rust's
  name is in camel case (`calls/numbers.rs`), and a float's math that Rust asks the C library for
  is asked of the platform's, through the runtime's `RustFloat` (`num/float/Libm.swift`). A
  `NonZero` is the integer it holds, in both back ends, and its methods the integer's
  (`rydshift_ir`'s `std_item/non_zero.rs`, `calls/non_zero.rs`).
  A span or a point of time is a value of the runtime's (`RustDuration`, `Instant`, `SystemTime`),
  made by its statics and asked by its methods (`calls/time.rs`), and an operator of one is its
  witness's (`witnesses/operators.rs`), a compound assignment what the operator gives, as Rust's
  impls assign it.
  A local is a Swift variable where Rust changes it as itself (`assigned.rs`). A binary's root
  file declares the program's `@main` (`entry.rs`), which runs `main` through the runtime's
  `Process` and ends the process by what it gives, as Rust's `Termination` impls do. An inherent
  impl of a dependency generates only the functions the package reaches of it. Threads are
  Swift's own (`capabilities.rs` expresses `Need::Threads`): `std::thread` is the runtime's
  `Threads`, its handles, scopes and builders (`calls/threads.rs`, `types/threads.rs`), a
  thread's closure, or a scope's, the `Owning` it is where it owns a value with glue, which the
  runtime drops once it returns, and handed the glue of what it gives, which the runtime runs
  where nothing joins it, or its panic's payload, and the `io::Error` a builder's spawn gives
  where the system refuses the thread the runtime's `IoError` of its code, written as Rust's
  `Repr` writes one (`io/IoError.swift`, which holds a simple message too, as
  `available_parallelism` gives one, `thread/Parallelism.swift`), which `thread::spawn` panics
  with as Rust's `expect` does; an atomic of a `bool` or an integer, of 128 bits too, is the
  runtime's `RustAtomic` over the `Synchronization` module's, and a bound by `AtomicPrimitive`
  Swift's requirement that the type is a `RustAtomicValue` (`witnesses/atomics.rs`); once a thread
  has started, every `MutSlice` reads and writes its elements under one lock
  (`slice/SharedElements.swift`), as threads may be lent disjoint parts of one vector and a
  Swift array is not written from two at once; a `thread_local!` is a static of the runtime's
  `LocalKey` over its initializer and, where its value has glue, that glue (`items/constants.rs`):
  each thread drops its values as it exits, the last made first and those a destructor makes too,
  before its join returns, and the thread that ends the process drops its own as the C library's
  `exit` does (`ThreadState` in `thread/RustThread.swift`), a key whose value is dropped giving no
  value from then on; `catch_unwind`, `resume_unwind`, `panic_any` and the panic hook are the
  runtime's (`calls/unwind.rs`), a payload of `panic_any` the `DynAny` of a box that owns the
  value, dropped where Rust drops its `Box<dyn Any + Send>`, and a
  panic's location is refused, as the generated code does not know it. Code of the main actor's
  starts threads as any code does. Its islands are native (`island/`): rustc compiles the crate for the Mac the program is built on as a static
  library, a library's `<crate>.island.a` beside its root file and a binary's
  `bin/<name>.island.a`, which holds its library's and its dependencies' island functions too;
  generated code calls each export through the C ABI. Each crate whose code calls into an
  island has a C module, `RydshiftIsland_<module>`, in `<crate>.island/` beside its root file
  (`island/header.rs`: a module map, and a header that binds each export's C name to its
  Mach-O symbol), which the file imports. A value that is one value of the machine crosses as
  its C type, and a slice of them or a `&str`, where every value of the function crosses as
  itself, as where its elements start and how many there are: the island borrows them where the
  program holds them, and changes a `&mut [T]`'s in place (`island/binding/slices.rs`, the
  runtime's `Island.lendSlice` and its kin). Anything more crosses through the byte codec
  (`island/binding.rs`, `island/wire.rs`, the codec of each struct and enum that crosses its
  `_islandCodec()`); a type whose values stay in the island is a struct of its `IslandHandle`, whose glue releases it through its drop
  export. A built island is checked by its archive's symbol table (`island/archive.rs`,
  `island/check.rs`), and the conformance check links the archive of each program it compiles
  (`conformance/islands.rs`).
  It reaches Apple's platforms (`host/`): a type of a framework is its path, each file imports the
  frameworks it names, Foundation and `RydshiftApple`, and a framework the build's platform does
  not have is an error where it is named; a call is Swift's own, each operand held in Rust's order
  before it is converted, and each value crosses through `RydshiftApple`'s `Bridge`
  (`host/conversion.rs`); a closure a binding hands the platform is a closure literal of the
  platform's type over the runtime's `Callback`, each call entered through `Boundary`, one called
  only during the call dropped once it ends (`host/callback.rs`). What Swift awaits is the
  runtime's future of it, `RydshiftApple`'s `awaiting` over an async closure that awaits the call
  and converts what it gives, and a Rust future a binding is handed, or a closure it is handed
  gives, is the runtime's future of it, one of the crate's polled through its witness
  (`host/future.rs`). A trait that stands for a protocol
  of Swift's (`adapter = ..`) is a protocol of only what makes an adapter (`_adapt`), and each impl's
  witness has its adapter, an `NSObject` subclass of the main actor's that holds the impl's value,
  drops it in its `isolated deinit`, and has a method for each requirement the impl writes and
  none other, each an entry through `Boundary` (`host/adapter.rs`, `host/requirement.rs`). A trait
  that stands for a protocol a type conforms to itself (`protocol = ..`, SwiftUI's `View`) has no
  protocol of its own: its impl is an extension of the type that conforms (`host/direct.rs`), and a
  bound by it a Swift constraint, handed no witness. What only the platform knows, a struct with
  `opaque = ..`, is `some P`: a local of it is inferred, and one Swift must be told is an error. A
  protocol with builders makes content of Rust's tuples and `()` where it crosses to the platform
  (`host/builder.rs`: `TupleView`, `EmptyView`), as a builder's argument, a closure of what Rust
  made, and as what a requirement gives. An impl of a type of the
  platform's is a namespace of its own
  (`impl_<index>`), which nothing the framework declares can collide with. What runs on the main
  actor is decided per item (`rydshift_ir`'s `host/swift/isolation/`, applied in
  `items/isolated.rs`): an item is the main actor's where it takes or holds a value bound to the
  main thread, calls a binding of the main actor's or one Swift awaits, names such an item or a
  type whose glue runs there, or uses an isolated conformance, and a trait impl's witness
  conforms on the main actor (`@MainActor P`) where a method or a default it takes does, or its
  trait stands for a protocol of Swift's. Everything else runs on any thread, and a thread's
  closure keeps the isolation of the code it is written in, as Rust's `Send` keeps anything bound
  to the main thread out of it. Code of the main actor's makes what a call through a bound it is
  handed gives through the runtime's `Fresh`, as Swift holds what a conformance that may be
  isolated gives apart from the caller's values. A static made by code of the main actor's, and
  `Send` or `Sync` of a value bound to the main thread, are refused. It declares two decisions of
  the program's (`decisions.rs`): `platform`, `macos` (the default), `ios` or `maccatalyst`; and
  `deployment`,
  the oldest version of the platform the program runs on, by default the runtime's baseline
  (`ApplePlatform::baseline`, macOS 15 and iOS 18): a call newer than it runs inside `if
  #available`, which its token proves, and a detection it covers is `Some` without asking
  (`host/call.rs`). A binding the build's
  platform never has is an error where it is called. How it reaches Apple's frameworks, and
  how an app is tested on each platform, is `docs/apple.md`.
  `conformance/` answers the conformance runner: it refuses a Swift older than 6.4, which
  `.swift-version` pins for swiftly, builds the runtime with SwiftPM and finds it where SwiftPM
  says, compiles a build's library as a Swift module with `swiftc -O -wmo`, its entries into one
  program that runs each by name, and each binary into its own, and fails on any warning but
  `unreachable_code`, Swift's report of a branch of the Rust program that its constants make
  dead. A build for iOS or Mac Catalyst is only checked (`conformance/platform.rs`): the
  runtime's modules are built for the platform's target and the library type-checked against
  them.
- `mirror/swift/`: `RydshiftMirror`, the runtime generated Swift imports, and `RydshiftApple`,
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
  `mirror/typescript` has them. Its text is UTF-8 bytes (`Str`); `String`, `Vec` and `Box` are
  final classes (`RustString`, `Vec`, `Box`) that hold what they own alone, so a move shares the
  object (and a type may hold itself through a box, which a Swift value cannot) and
  a `&mut` of one is the object; its iterators (`iter/`) are subclasses of `Iter`, each adapter
  and source ported from the standard library of the pinned toolchain, which is what they are
  held to: each overrides the methods of `Iterator` its Rust type overrides (`advance_by`,
  `nth`, `fold`, `try_fold` and their kin) and forwards them as it does, so the program's
  closures run on the items and in the order Rust's do, and says whether it is `TrustedLen` and
  how it may be read by position (`Access`, Rust's `TrustedRandomAccess`), which choose the
  paths Rust's `zip`, `eq` and `collect` take; a type's `Hash` is its `HashWitness`, handed the
  witness of the hasher, a `HasherWitness` whose methods the program does not write are Rust's
  defaults, so a hasher is asked what Rust's is, and `DefaultHasher` is Rust's SipHash-1-3
  (`hash/`); a `HashMap` is hashbrown's table, ported byte for byte (`collections/hash-map/`),
  made with closures of how its keys hash and compare, since only its construction is handed
  their impls, so a map whose hasher a program sees iterates and grows as Rust's, and one of
  `RandomState` hashes with SipHash-1-3 keyed as Rust's is; its `Default`, a witness and so a
  type, is told the table's group and its entries' size as types (`hash-map/TableShape.swift`);
  each method that drops what the map
  holds is handed the `EntryDrops` of its keys and values, and its drain is a `TableDrain`, whose
  drop drops what it still holds until one panics, leaving the table no buckets, as hashbrown's
  `RawDrain` does; a `VecDeque` is a ring, and its
  sorts, selection, `BinaryHeap` and B-tree (`slice/sort/`, `collections/`) are ports of Rust's,
  held to the same oracles as `mirror/typescript`'s, the B-tree's drops made with the glue a
  collection is made with (`EntryDrops`); its `Future` (`future/`) steps its body once per poll,
  and is poisoned once its body panics, as Rust's coroutine is,
  and its `Poll`, `Waker` and `Context` are Rust's (`task/`); its `Rc` (`rc/`) is an object over
  an allocation that counts its strong and weak references, and `Cell` and `RefCell` (`cell/`)
  objects, a `RefCell`'s borrows counted by the guards it gives, `Ref` and `RefMut`, which read
  and give back their borrow through closures, so a mapped one keeps the cell's, its counts
  atomic, as `Arc` is the same pointer; its `Mutex` and `RwLock` (`sync/`) are objects a guard
  holds until it drops, which another thread waits for, a lock taken again where the thread holds
  it a panic, as Rust allows of what never returns there, and poisoned as Rust's are, by a write
  guard given while no panic unwound that drops as one does (`Panics.panicking`, the thread's, true
  inside the runtime's unwinding cleanup and the hook); its threads (`thread/`) run over pthread,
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
  standard output is a reentrant lock around its line buffer, and standard error one around the
  stream, as Rust's `Stdout` and `Stderr` are (`io/Io.swift`); its `Duration` (`time/`) is
  Rust's, its float seconds rounded on the float's bits and its `Debug` Rust's `fmt_decimal`, and
  its `Instant` and `SystemTime` read the clocks Rust's do, as Rust's Unix `Timespec`; its
  `Formatter` writes to a sink as
  Rust's does, its builders (`fmt/Builders.swift`) too, and text is searched by a pattern as
  Rust's `Pattern` searches it, a char, a set of chars, a closure or text each a searcher of
  Rust's (`str/Pattern.swift`), which its splits and matches step (`str/Split.swift`), and a float
  as Rust's does (`num/float/`): the shortest digits from Swift's own, of two as near the one
  further from zero, and every rounding on the float's exact decimal expansion
  (`Decimal.swift`); its `char/UnicodeTables.swift` is generated beside
  `mirror/typescript`'s (`pixi run generate:unicode`). Its `island/` calls an island linked into
  the program: `Island.call`, `send` and `sendChanging` call an export through the C functions
  of its crate key's support (`IslandEntries`), flush what waits on standard output first, and
  throw a panic the island caught as the program's own; `Island.lendSlice` and its kin
  (`IslandSlices.swift`) hand an export where a slice's elements are, a `MutSlice`'s those of what
  holds them in a program of one thread and otherwise a copy written back under their lock;
  `IslandCodecs` is the host's half of
  `mirror/island/src/wire/`, held to `corpus.txt` (`IslandWireTests`), and a formatter crosses
  as its options (`Island.formatter`, `Island.formatted`).
- `mirror/typescript/`: `@rydshift/mirror`, the runtime the generated code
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
  An iterator is the same (`Iter.map(iterator, f)`), so generated code wraps calls where Rust
  chains them; the iterator class keeps only what an adapter overrides (`next`, `nextBack`,
  `sizeHint`, `len`, `drop`). Each function gives the exact class it makes (`Iter.map` a
  `MapIter`), and the back end types an iterator as the class of its Rust type
  (`types/iterators.rs`). A record of `Clone` of an iterator or a closure is a function of
  its namespace (`iter/clone.ts`: `Iter.cloneMap(source, mapper)`; `Closure.cloneRemade`),
  handed the records the Rust type's `Clone` impl asks for, in its order
  (`StdIterator::clone_parts`). A function that consumes an `impl IntoIterator` (an `extend`, a
  formatter's `entries`) takes it through `consume` (`iter/consume.ts`), which drops an iterator
  once it ends. No namespace exports a function named `then`: a module with
  one is a promise to whatever awaits it. The numeric
  modules (`src/num/integer/namespaces/i8.ts` to `usize.ts`, `src/num/float/namespaces/f32.ts`
  and `f64.ts`) are generated: `pixi run generate:numeric` writes
  them from `src/num/integer/` and `src/num/float/`, so change those and regenerate.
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
  design, and where a thread may wait, is `docs/multithreading.md`.
  `browser/` is not a family of `std` either: it stands between Rust and the platform.
  `host.js` is the platform's global object, typed by the generated `globals.ts` (written by
  `tooling/browser/`, so nothing depends on TypeScript's `lib.dom`). `Browser.attempt` turns
  an exception a binding may throw into its `Result`, and any other into a panic;
  `Browser.callback` makes a function the platform calls from a Rust closure, each call an
  entry into the program (`boundary.ts`: a panic there ends the program as `main` ends it);
  `Browser.promise` is a future over a promise, `Browser.spawnLocal` polls a future on the
  event loop, `Browser.detect*` detect features, and `Browser.gated` reaches a member an engine
  may lack, which generated code reaches only with its feature's token.
  `kernels/` is the package's second entry (`@rydshift/mirror/kernels`): its `Kernels` are the
  float functions of `num/libm/` the port computes slowest, as Rust's own compiled to
  WebAssembly, carried as text in the generated `kernels/bytes.ts` and compiled as the entry loads,
  so nothing is fetched. A build with WebAssembly calls those in place of the port
  (`rydshift_typescript/src/kernels.rs`, `runtime/kernels.rs`: which functions, and their names), and
  one without is told which it calls. Nothing else imports the entry.
- `rydshift/`: the platforms for translated Rust, the crate a program depends on: each a module
  behind a feature of its own. The web's is `rydshift::web` (`src/web/`, feature `web`), the
  browser for translated Rust; Apple's is `rydshift::apple` (`src/apple/`, feature `apple`), whose
  `host` has what every Apple binding stands on: `Absent`, which no value has, the proofs
  `Platform` and `MainThread`, which natively are never made, and `Error`, what a binding that
  throws gives. `src/apple/core_graphics/`, `src/apple/foundation/`, `src/apple/swiftui/`,
  `src/apple/appkit/` and `src/apple/uikit/` (features `core_graphics`, `foundation`, `swiftui`,
  `appkit` and `uikit`) and the
  availability tokens they share (`src/apple/available/`) are generated by `tooling/apple/`, made
  the same way as `sys` is. Written by hand on top, each until its guard is dropped:
  `src/apple/actions.rs`, a control's action calling a closure, through `RydshiftApple`'s
  `ActionTarget`, `src/apple/timers.rs`, a timer on the main run loop (`TimerTarget`),
  `src/apple/notifications.rs`, a notification center's observer (`NotificationTarget`),
  `src/apple/application.rs`, a UIKit app whose scenes a closure makes the windows of, through
  `RydshiftApple`'s `runApplication`, `src/apple/keyed.rs`, views SwiftUI tells apart by ids
  Rust gives them, `RydshiftApple`'s `Keyed`, a `ForEach` of them, `src/apple/either.rs`, one
  of two views (`Either`, a `switch` of SwiftUI's builder), `src/apple/task.rs`, `Pending`, what
  Swift awaits as a Rust future, whose `Future` is the platform's own, `spawn_local` and `sleep`,
  `src/apple/tasked.rs`, SwiftUI's `task` over a closure that makes a Rust future, and
  `src/apple/hosted.rs`, a view of AppKit's or UIKit's in SwiftUI's content (`HostedNsView`,
  `HostedUiView`: `RydshiftApple`'s, SwiftUI's `NSViewRepresentable` and `UIViewRepresentable`
  over a closure that makes the view and one each update hands it). An Objective-C protocol is a handle of `any` of it
  (`AnyNsWindowDelegate`) and a trait (`NsWindowDelegate`) a type implements to conform to it
  through an adapter, which the handle's `new` makes; only the platform calls a requirement an
  impl leaves out (`resolve/host/apple/protocol.rs`). Its attributes are the `rydshift_tool` tool's, not `rydshift`'s, since a crate of
  that name hides a tool of the same in every crate that depends on it.
  `src/web/sys/` is generated by
  `tooling/browser/` from webref's WebIDL, browser-compat-data and the specifications'
  algorithms: a handle type per interface, a function per way each member can be called, a
  struct per dictionary, an enum per enumeration, union and set of exceptions, and in
  `sys/features/` a token per feature not every engine ships, which a member of it takes and
  `detect` gives. `sys` is one module made of the files it includes (`include!`), a spec's files
  side by side, so no list of names outgrows a file, and the generator formats each file itself,
  since `cargo fmt` does not follow an include. A function that would take more than seven
  parameters takes one struct of them by name (`TexImage2dArguments`, `host(arguments)`), whose
  fields the call hands the platform as its arguments (`arguments.ts`). Every item is ordinary
  Rust with a platform's attribute; without a browser no value
  of a handle exists, so nothing reached from one runs. Each event type has a trait in `sys`
  (`OnClick::on_click`), implemented for the interfaces webref says dispatch it, typed by the
  interface every engine dispatches it as. The rest is written by hand on top: `events`
  (listeners removed with their guard), `timers`, `render` (animation frames), `task`
  (`spawn_local`), `net`, `storage`, `console`, and `worker`: a public function of the crate run
  in a worker, its messages crossing as the bytes the island's codecs write. The build writes the
  worker's module beside the function's (`<module>.worker.<function>.ts`, `host/worker.rs`), and
  spawns it as `new Worker(new URL(..), { type: "module" })`, which bundlers find workers by.
- `mirror/runtime_kernels/`: what the kernels are compiled from, and `embed.ts`, which writes
  them into the runtime: `pixi run build:kernels`, which `build:mirror`, `test` and `test:mirror`
  run first. One export for each kernel, Rust's own function. A function joins it where the port is much slower than it in
  `mirror/kernel/benchmark.ts`, and where a faster port can be written exactly, that comes first.
- `mirror/kernel/`: Rust's own standard library exported for `wasm32`, with the scripts that
  compare the runtime against it: its float math (`oracle.ts`), its integers' arithmetic, bit
  operations, casts, formatting and parsing (`integers.ts`), and its floats as text, text as
  floats and every character's case and properties (`text.ts`). Each compares the text Rust's
  `Debug` writes of every result, and a panic on one side must be a panic on the other. A test
  oracle, and the source of the runtime's Unicode tables, never part of the runtime. Its binary
  `sort_oracle` is native: it runs Rust's sorts, selection and `BinaryHeap` on generated cases,
  for element types of every size and of each `Copy` and `Freeze`, with comparisons that order,
  answer at random and panic, and writes which elements each case compared, in order, how it
  ended and where it left them; `sorts.ts` replays every case through the runtime. Its binary
  `float_text_oracle` writes what each placeholder `text.ts` checks writes of the same floats
  (`src/oracle/float_text.rs`, which the kernel's export shares), for the Swift runtime's
  `FloatText` (`mirror/swift/Oracles/`) to replay. Its binary `location_oracle` makes each panic
  of the standard library's that is not `#[track_caller]` (overflow in `Sum` and `pow`, capacity
  overflow, a sort's order violation, a panic in cleanup, a failed spawn) and writes where Rust
  reports it, which depends on the machine that builds (`rust-src` installed or not). Native,
  since what a sort does follows the layout of the host the program stands in for, and a panic
  must unwind to show what it leaves. Its binary `btree_oracle` runs sequences of operations on
  `BTreeMap` and `BTreeSet`, with the same comparisons, and writes what each gave, which keys
  each comparison compared and which values each drop dropped; `btrees.ts` replays them through
  the runtime's B-tree (`collections/btree-map/tree/`). What both oracles share is in
  `src/oracle/`, and what their replays share in `comparisons.ts`. The Swift runtime's replays of
  the sort and B-tree oracles are `Sorts` and `BTrees` (`mirror/swift/Oracles/`), over what
  `Support` has of `comparisons.ts`.
- `mirror/island/`: what a crate with islands stands on. `src/support.rs` runs an
  island function for an export, catches a panic with its message and every destructor run,
  and hands the host what was written. Its panic hook prints nothing on a thread running an
  island function for its caller: the program reports the panic that reaches it, and one the
  island catches itself is silent. A thread the island spawned reports its panics through the
  hook it found, as Rust's does (`tests/hook.rs`, in a process of its own). `src/wire/` is
  the island's half of the byte codec (`mod.rs`), how an export lends a function what the
  function borrows (`lend.rs`: `Lent`, and `LentMut` for what it borrows to change), and the
  handles of values that stay in the island (`handle.rs`). The compiler writes the support
  into the crate an island is compiled from as it is, and serves the codec's files beside
  the crate's root where the module tree looks for them, so the support names nothing but
  `std`, and a file of the codec nothing but `std` and its own module tree. The crate around
  them exists to compile and test them, and the fixture probe takes a panic's message the
  way the support does. `corpus.txt` is values and the bytes they cross as:
  the tests of both halves of the codec read it, so a change to the bytes is a change to it.
- `mirror/island_probe/`: a crate with islands written by hand, the support source included
  as a module of it the way an injected crate has it. `pixi run build:island-probe` builds
  it for `wasm32-wasip1` with a standard library compiled to unwind, which is how an island
  is built. Unwinding must be asked of the compiler by flag (`-C panic=unwind`) and needs
  `-Zbuild-std`: a cargo profile cannot ask for it on a target whose default is to abort,
  and a build without it succeeds and aborts on a panic.
- `fixtures/`: the parity fixtures crate. Each `pub mod` in `src/lib.rs` is a
  module whose `pub fn main()` and `pub fn panic_case_*()` are test entries. An entry may be
  an `async fn`: the fixture probe polls its future with a waker that does nothing until it is
  ready, and the TypeScript back end's fixture driver (`rydshift_typescript/conformance/driver.ts`)
  does the same through the runtime's `Future.drive`.
  `fail/` holds programs the compiler must reject, each a single file or a package directory.
  `crates/` holds packages that pin the output layout: each lists in its `layout/<back end>.txt`
  every file its build writes with that back end. `landed/<back end>.txt` lists what a back end
  that is still landing is held to (`test_runner/landed.rs`): only those modules, binaries,
  published runs, reject fixtures and layouts run for it, and its suites are built from a
  package of only the modules listed, whose sources are the suite's own, since one module a
  back end cannot translate leaves its whole crate unwritten: its private modules, which the
  fixture modules share, and its `rydshift.toml` come with them, its dependencies at a path
  are named from where the suite is, and the workspace's profiles are its own.
  `apple/` (`fixtures_apple`) calls Apple's bindings, over what Foundation does on every platform,
  whose code that calls a binding of the main actor's runs there: those
  `rydshift::apple::foundation` generates, and what it calls of
  Foundation's data types, which the generator leaves out, bound by hand in its `bound` module;
  its `counts` module binds a count as a `usize` by hand, which the generator never does. `appkit/`
  (`fixtures_appkit`) calls AppKit's, on macOS alone. `swiftui/` (`fixtures_swiftui`) makes
  SwiftUI's views and an app over `rydshift::apple::swiftui`, type-checked by Swift.
  Natively no binding runs, so each entry of either runs through the back end alone and is held
  to what its `expected/` says the Rust does (`<module>.<entry>.txt`, and `.panic` for a panic).
  `islands/` is a fixtures package of its own (`fixtures_islands`) whose `rydshift.toml` opts
  in to islands: its modules have functions set aside for an island. `wrapping/` is one
  (`fixtures_wrapping`) compiled without overflow checks, as a release build is, which the
  workspace manifest sets for the package: an integer that overflows wraps there, in the
  operators and in what the standard library computes with them (`pow`, `abs`, `sum`, the
  operator traits' records), as `#[rustc_inherit_overflow_checks]` makes it in Rust.
  `bigint/` (`fixtures_bigint`) holds `isize` and `usize` as bigints, and has values of
  them past 2^53. `strings/` (`fixtures_strings`) measures text in UTF-16 code units, which
  are Rust's bytes wherever it is ASCII. A package the probe runs is compiled by LLVM
  (`.cargo/config.toml`), since the dev profile's Cranelift emits no unwind tables; the gate in
  `tooling/tests/unwinding.rs` names one that is not.
  `translation/` (`fixtures_translation`) is built
  natively with overflow checks and translated with `integers = "wrapping"`, which a module
  table, a module attribute and item attributes set back to `checked`: an overflow panics on
  both sides only where its scope is read. Its `bounds` module is translated with `bounds = "unchecked"` by its
  table, every index in it in range, and one item sets `checked` back. `decided/`
  (`fixtures_decided`) sets decisions a back end declares of its own (TypeScript's `formatting`
  and `f32`) for a module by its table: a suite names the back end's decisions its settings set
  (`Suite::decides`), and only a back end that declares them all (`Description::decisions`)
  builds it, as `bigint/`, `numbers/` and `strings/` are TypeScript's `holding` and `strings`.
  `wide_atomics/` (`fixtures_wide_atomics`) runs atomics of 128 bits, which every Apple target
  has and WebAssembly does not: a suite names the needs only a back end that expresses them can
  build (`Suite::needs`), and only one that does (`Description::expresses`) builds it.
  `edition2021/` (`fixtures_edition2021`) is of edition 2021, whose temporaries outlive
  2024's: a block's tail expression's outlive its locals, an `if let` scrutinee's its `else`.
  `dependent/` (`fixtures_dependent`) reaches into `dependency/` and `dependency_base/`, one of
  which depends on the other; `dependency_base` has an item that cannot be translated and that
  nothing reaches, and a build script. `dependency_derive/` is a derive both use, which runs on
  the host. `either_two/` is a crate named `either` of a later major version than the one from
  crates.io `fixtures_dependent` also uses: two crates of one name in one build. `islands_dependency/` is a dependency of `fixtures_islands` with functions
  set aside for an island. `threads/` (`fixtures_threads`) opts in to islands and runs
  threads: a back end that expresses them (Swift) translates them, and for one that does not
  (TypeScript) its island is compiled for threads, apart from `fixtures_islands`, whose island
  is not.
  `abort/` (`fixtures_abort`) is a workspace of its own whose profile aborts on a panic, which
  no package of the main workspace can ask for alone: it has binaries only, which the runner
  builds natively itself (`Run::Binaries`), and its translation and its island abort because
  the profile says so.
- `tooling/`: `test-runner`, the conformance runner, `fixture-probe` (runs fixture entries
  natively), `generate-numeric-modules.ts` (writes the
  runtime's numeric modules, from the generators in `numeric-modules/`), `measure/` (bundle
  size and speed of generated code against a build of the runtime, bundled with Vite) and
  `browser/`, the generator of the bindings of `rydshift::web` (`pixi run generate:browser`; its
  inputs are pinned in `inputs.ts` and cached under `RYDSHIFT_BROWSER_INPUTS`, by default
  `target/browser-inputs`). A member throws what the steps of its algorithm throw or reject
  with, in it and in what it calls (`throws.ts`); where webref has no algorithm, web-sys's
  `catch` says whether it throws, and a promise may reject with anything. What a member gives
  is typed by what every engine that ships it gives (`widening.ts`). A member of a dictionary or
  a value of an enumeration only some engines take (browser-compat-data files them under the
  operation, `gates.ts`) is held with its feature's token (`Detected`, a variant holding it),
  detected by calling each operation that takes it with values that stop it before it runs: the
  platform converts every argument first, a dictionary's members inherited first and each by
  name, so whatever is read after the place stops the call (the runtime's `probe.ts`). Where no
  call can be stopped after it, a member is a plain field, since an engine ignores a member it
  does not know, and a value is left out where the platform never gives it, since an engine
  rejects one it does not know. What the engines were
  seen to do where no data says is in `observed.ts`, which the vanilla playground's
  `e2e/observed.spec.ts` checks in each engine.
  `apple/` generates `rydshift::apple`'s modules (`pixi run generate:apple`) from the symbol
  graphs Swift extracts from one Xcode's SDKs, for each platform (`inputs.ts`, cached under
  `RYDSHIFT_APPLE_INPUTS`, by default `target/apple-inputs`): a platform has what its own graph
  has, Catalyst what iOS has where it says nothing (`model.ts`); a type is bound as a handle, a
  raw value, cases or a record (`plan.ts`), and what the graphs name without declaring is in
  `known.ts`; each member is a binding (`bindings.ts`) named by Swift's name, its labels and then
  the types it differs in (`naming.ts`), and each Objective-C protocol's requirements are its
  trait's methods, Swift asked whether it takes each adapter (`protocols.ts`). Raw values come from a program run on the Mac, and every
  binding and record is type-checked by Swift on each platform as a translation writes it
  (`probe.ts`); what is left out, and why, is `skipped.txt`. What both generators share is
  `bindings/`.
  `src/suites.rs` lists the fixture packages the runner compiles and runs.
- `playground/`: SvelteKit and vanilla JavaScript demos, and `apple/`, apps made from Rust:
  `appkit/` on the Mac, `uikit/` on iOS and Mac Catalyst and `swiftui/` on all three, each a
  crate translated to a Swift package (`scripts/transpile.ts <app>`), an Xcode project xcodegen
  generates from its `project.yml`, and XCUITests (`pixi run apple:test:macos`, `apple:test:ios`,
  `apple:test:catalyst`, and `apple:test:swiftui:<macos | ios | catalyst>`).

## Building and running

```bash
pixi run build
pixi run rydshift build --manifest-path <Cargo.toml> [-p <package>] [--target-dir <dir>] [--backend <name>] [--islands] --out <dir>
pixi run rydshift compile --backend <name> [--bin] [--islands] <file.rs> --out <dir>
pixi run rydshift package --manifest-path <Cargo.toml> [-p <package>] [--backend <name>] --name <@scope/name> [--specifier <specifier>] --out <dir>
```

`build` reads `rydshift.toml` beside the package manifest, then at the workspace root
(`RYDSHIFT_CONFIG` overrides the path; `driver/config.rs`). `backend = "<name>"` names the back
end, as `--backend` does, and a build that names none is an error. `islands = true` is the same as
`--islands`. `features = [..]` are the package's features the build enables, as cargo's
`--features` does, so a build per platform says what its code is for. Every crate compiled for
the target is given `cfg(rydshift)`, and `cfg(rydshift_platform = "web")` or `"apple"` for each
platform the back end reaches (`driver/tool.rs`), which code that is for one platform matches
on; an island's sessions are told of them by the build that runs its cargo
(`RYDSHIFT_PLATFORMS`). An `[island]` table sets items aside for the island whatever they need:
`functions` lists paths to functions and methods (`codec::tables::Table::lookup`), `modules`
paths to modules whose every function and method goes, the modules in them too. Each path is
read once into its crate and names (`island/path.rs`), handed to the wrapper as
`RYDSHIFT_ISLANDS`, and matched against the items of its crate (`resolve/classify/forced.rs`):
a path that names nothing, several items, or an item that cannot be an island by name (a
constant, a static, a generic function, one written in a function, a method its trait
provides) is an error, and so is a crate the package does not have, or `[island]` without
the opt-in. Unknown keys are errors.

`[translation]` sets the translation decisions of the whitepaper's §4 for every crate of the
build, `[translation.modules."crate::path"]` for a module and the modules in it, and
`#[cfg_attr(rydshift, rydshift_tool::translate(decision = "strategy"))]` for an item or a module
(behind `cfg_attr`, since rustc knows the `rydshift_tool` tool only in rydshift's sessions). The
driver's decisions are Rust's semantics; a back end declares its own, how its output is written,
in its `Capabilities` (`rydshift_ir`'s `translation/declared.rs`: a key, its strategies or any text,
a default, and whether only `[translation]` sets it), and the driver reads both from every scope
alike. Each scope is read once into `Settings` (`translation/`), every key and value checked
against the decision it sets, and an item is translated with the
innermost setting: its own attribute, then each item and module around it, a module's table
after its attribute, then `[translation]`, then the default (`resolve/translation.rs`). A
decision or strategy that does not exist, a decision set twice in one scope, and a table that
names no module of a crate of the package are errors. The build notes what `rydshift.toml`
decides away from the defaults, and each session each attribute that does, at its item. The
decisions are only those with something to trade: how a value is written (an `Option`, a
`Result`, a struct, an enum, a name) has one translation, as data and functions of modules,
never classes. The driver's: `integers`, `wrapping` or `checked`, which the crate's overflow mode
carries for every item that differs from the rest of the crate, or `unchecked`, on the author's
word that nothing overflows or divides by zero, where an operator is the output language's own
(`rydshift_ir::operator::Overflow::Unchecked`; for TypeScript
`expressions/construction/unchecked.rs`, on a number or a bigint as the program holds the type);
`bounds`, `checked` or `unchecked`, where indexing by a position, `unwrap` and `expect` take the
author's word (the runtime's `indexUnchecked`, `unwrapUnchecked`, `expectUnchecked`); and
`panics`, `throw`, `abort` or `immediate-abort`, by default what the profile's `panic` says
(`Resolver::program`): under an abort every module tells the runtime so first
(`abortOnPanic`), the runtime's `panic` reports and aborts where it is, and an island is
compiled with the same strategy (`driver/island/panics.rs`), its support's hook leaving the
host the panic's message before it traps. What an item is translated with of the decisions a
narrower scope can set is `rydshift_ir::decisions::Decided`, which `Decisions` keeps for the
crate and every item that differs, a back end's own as they are written (`Chosen`), and the
TypeScript back end reads it into its own strategies once (`rydshift_typescript/src/decisions.rs`)
and through `TsCodegen::decided`. TypeScript declares `f32`, `exact` or `f64`, where an `f32`'s
arithmetic, casts and operator records are not rounded; `formatting`, `exact` or `template`, where
`format_args!` is one template literal (`rydshift_typescript/src/format/template.rs`): the array of
arguments the macro binds to a local is kept for it (`keeps_template_arguments`) in place of
being emitted; `holding`, how integers are held (below); `imports`, `ts` (the default), `js` or
`none`: how the output's modules name one another, by their files, by the `.js` files they are
compiled to, or by their paths alone (a worker is still started from its `.ts` file then, which a
bundler finds); `runtime`, the specifier generated code imports the runtime by; and `strings`,
`utf8` or `utf16`, what text is measured in, which every module tells the runtime
(`measureInUtf16`, `rydshift_typescript/src/prologue.rs`). A decision that decides how values
are held, how the output's files link, or what the runtime does is the program's
(`rydshift_ir::Program`, which every crate carries) and is set in `[translation]` alone: a value
made in one scope is read in another. What of it a back end says a published translation shares
with the program that imports it (TypeScript's `holding` and `runtime`) is in its registry entry,
and a program imports only one that shares it. Each decision's strategies are a `strategies!`
table, the driver's in `translation/strategy.rs` and a back end's beside it.

How a TypeScript program holds its integers is `holding` (`IntegerHolding`). Under `bigint`,
`isize` and `usize` are bigints (the runtime's `UsizeWide` and `IsizeWide`), and the runtime still
counts in numbers; under `number`, the 64- and 128-bit integers are numbers (`U64Number`, `I128Number`:
exact up to 2^53, each bound the power of two nearest it, as `usize`'s is), and the runtime
still holds them as bigints. The resolver notes where the signature of each standard function a
call reaches has an integer of its own (`resolve/crossing.rs`: in its parameters, its output, the
closures it calls and the items of the iterator it makes), whatever the back end, and wraps the
call's arguments and value in `IntegerCrossing` with where they are. Before it generates, the back
end keeps only the sites the program holds otherwise than the runtime
(`rydshift_typescript/src/lowering.rs`, over `rydshift_ir`'s `walk.rs`), and converts each through
the runtime's `IntegerCrossing` (`rydshift_typescript/src/calls/crossing.rs`). An integer that reaches a
standard function as a type parameter is the program's own and crosses as it is. What no signature shows is handled where it is generated: an index the runtime reads
(`runtime_index`), the iterators that count (`enumerateWide`, `charIndicesWide`), a record of the
crate's iterator handed to the runtime (`fromRecordWide`) and a hasher of the crate's (`ofWide`).
A registry entry says how its translation holds them, and a program imports only one held alike.
The runner builds `fixtures` a second time under `holding = "bigint"`, again with `imports = "js"` and
`runtime` named otherwise, which Deno runs with sloppy imports: the strategies the back end's
conformance description lists (`rydshift_typescript/src/conformance/mod.rs`).

With the opt-in, a library with functions set aside is compiled a second time, by rustc for
the target its back end describes (`IslandHost`), or its threaded one when anything set aside
runs threads (an island that holds several crates' is compiled for threads when any of theirs
is). For TypeScript that is `wasm32-wasip1`, or `wasm32-wasip1-threads`, into
`<dir>/<crate>.wasm`; the generated `<dir>/<crate>.island.ts` loads it and every module with a
binding imports that. Its second run is `cargo rustc --lib --crate-type cdylib
-Zbuild-std=std,panic_unwind` with `-C panic=unwind`, through the same wrapper: the first
build of a target directory compiles the standard library and needs the network for its
dependencies. For Swift it is the host's own target, a static library whose standard library is
the toolchain's, built only where a profile aborts immediately, as every crate linked with one
must be. An island is always optimized (`opt-level = 3`), the standard
library compiled for it too, with the overflow checks and debug assertions of the profile the
crate was analysed with: run time is worth more than build time. The flag joins `CARGO_ENCODED_RUSTFLAGS` or `RUSTFLAGS` when
the build has one, and is a `build.rustflags` configuration otherwise. The result is
refused unless it exports every island function, takes nothing its host does not provide
and can unwind, which the back end checks. It links with `--allow-undefined`, so a function the crate declares in an
`extern` block and nothing defines becomes an import, and an import its host does not provide
is reported where the crate declares it (`classify/foreign.rs`). When a crate's island cannot
be built, every file generated for the crate is removed (`Manifest::output`): none of it can
run without the island.

Every cargo run of a build, the analysis and the islands, uses the cargo and the rustc of the
toolchain rydshift links (`driver/toolchain.rs`, from the sysroot of its `rustc_driver`),
wherever the build is started: a directory with another toolchain, or none, would compile
dependencies with a compiler the analysis cannot read, and the island's `-Z` flags take a
nightly cargo.

A binary with functions set aside is compiled the same way with `cargo rustc --bin <name>
-- -Zwasi-exec-model=reactor`, into `<dir>/bin/<name>.wasm`, with its library linked in and
the library's exports written into it: a binary's island is the program's. Its root module
claims it (`Island.claim`) before it imports anything else, and a library's loader
(`Island.load`) takes the claimed island in place of its own, so a program has one copy of
each static. Every export is named by its crate's key (`rydshift:lib:<crate>:island:<id>`,
`rydshift:bin:<crate>:outcome`), so a library's and a binary's do not collide. A binary whose
island is a crate type cargo takes only for a library (Swift's static library) is compiled by
`cargo rustc --bin <name>` with its session told the type and the file
(`RYDSHIFT_ISLAND_BINARY`, `island/binary.rs`), which compiles that binary's crate as the type
with `--emit=link=<file>`: its Rust `main` is then a function nothing calls, and the program's
`@main` runs the translated one.

`rydshift compile` analyses the file in process; when something in it needs an island, it
writes a package around the file under `RYDSHIFT_COMPILE_DIR` (by default
`rydshift/compile` in the user's cache directory, never a directory other users can write
to) and builds the island from it the same way, with one target directory for every file, so
the standard library for the island's target is compiled once.

A library crate's root module is `<dir>/index.ts` and its module `a::b` is `<dir>/a/b.ts`.
A binary crate's is `<dir>/bin/<name>.ts`, which ends by running `main` through the runtime's
`Process`, with its modules under `<dir>/bin/<name>/`. A dependency's modules are laid out as a
library's under `<dir>/deps/<crate>-<version>/`. A library's top-level module whose name,
without its trailing underscores, is `index`, `bin` or `deps` takes one more underscore
(`rydshift_typescript/src/paths.rs`), so nothing two crates write is the same file. The runner
finds a module's file by the layout the back end describes (`rydshift_ir`'s
`plugin/conformance.rs`), which follows the same rule.

An id of the IR names the crate it is of by rustc's `StableCrateId` (`CrateKey`), and an
index in it. Each crate's session writes its resolved IR under the build's target directory
(`RYDSHIFT_LINKS`, a file per crate key), and the session of each crate that depends on it,
which cargo runs after it, links every such file of the crates it depends on: their items
keep their ids and are found by their keys, their modules are `Crate.linked`, named as each
names them and never generated again, and the crate imports them from where each is generated.
A binary links its package's library this way. Whatever decides between translated code and
the standard library's asks `Resolver::is_user`, never `is_local`.

`build` analyses every crate built for the target: cargo runs rydshift as `RUSTC_WRAPPER`
with `--target` set to the host, so build scripts, proc macros and what only they use are
compiled for the host without it, and compiled as they are. A dependency's session keeps its
IR and generates nothing; what cannot be translated in it is kept with the item it is in
(`resolve/deferred.rs`), and an item that uses one fails with it. Each crate of the package
writes what it reaches of its dependencies (`RYDSHIFT_REACH`), and once cargo is done the
driver follows that through the dependencies' IR and generates what is reached, and nothing
else, into `deps/` (`driver/dependencies.rs`). A crate of the package that uses an item of a
dependency that cannot be translated is rejected there, with the dependency's diagnostics as
notes. An item with a platform's attribute (`rydshift_tool::web`) is the platform's, whatever crate
declares it: a call of it is the platform's operation wherever it is, and an error where the
back end does not reach the platform. Cargo
keeps a dependency it compiled for as long as its source is the same, so the analysis under
the target directory is cleared whenever the rydshift executable, the opt-in, `[island]` or
the registry changes (`driver/freshness.rs`).

A dependency the registry has a translation of, for its version, its features and
`CONVENTIONS` (the back end's naming and calling conventions, raised whenever they change),
is still analysed, and imported from its package by the entry's specifier; an item the entry
lists as absent fails where it is reached. The entry names an absent item by its `ItemPath`, its
path from the crate's root with rustc's disambiguators: an item's key is rustc's hash of the
crate's identity too, which cargo makes differently for each profile and dependency graph. The registry is `registry.toml`, built into
rydshift, empty; `RYDSHIFT_REGISTRY` names another. `rydshift package` translates a library,
every item of it that can be, into a package with what its back end describes it to its
registry with (`Codegen::package`: for TypeScript a `jsr.json`, and `jsr:<name>@<version>` as
the specifier by default) and its registry entry, and
refuses a library that uses a dependency with no published translation, and one with an island:
a program that uses it would hold the statics its island functions share both in the package's
island and in its own.

With the opt-in, a dependency's functions set aside are compiled into the island of the
package's crate that reaches them, which is the program's island: a crate that links a
dependency with island functions has an island even with none of its own, the driver hands the
island build a manifest for each dependency whose island functions are reached, and the island
session writes its exports into the dependency's source as rustc reads it. A dependency's
generated code loads the program's island under its own key, and `Island.load` gives every
crate that loads one address the same instance, so a program has one copy of each static.

`rust-toolchain.toml` pins the nightly with its `rustc-dev` component. rydshift
uses `rustc_private`, so bumping the pin can require changes wherever compiler
APIs moved, and in `resolve/format.rs` if the `format_args!` template encoding changed.

## Testing

```bash
pixi run test          # build, then the parity suite
pixi run test:verbose  # with full diagnostics and stdout diffs
pixi run test:mirror   # runtime library tests: builds the island probe, type-checks, then Vitest
pixi run test:mirror-swift # the Swift runtime's tests, with Swift Testing
pixi run test:float    # the float math port against Rust's own, two million inputs per function
pixi run test:integers # every width's integer operations against Rust's, at the edges of each
pixi run test:text     # float formatting and parsing, and every character, against Rust's
pixi run test:text-swift # the Swift runtime's float formatting, against Rust's
pixi run test:sorts    # the sorts, selection and binary heap against Rust's, comparison by comparison
pixi run test:btrees   # BTreeMap and BTreeSet against Rust's, comparison by comparison and drop by drop
pixi run test:sorts-swift  # the Swift runtime's sorts, selection and binary heap, against Rust's
pixi run test:btrees-swift # the Swift runtime's B-tree, against Rust's
pixi run test:unit     # Rust unit tests, and the gates on the tree (the 500-line limit, diagnostics, unwinding)
pixi run test:generator # the bindings generators' rules, on samples of IDL, spec text and symbol graphs
./target/debug/test-runner [-v] [--no-run] [--jobs <count>] [--suite <package>] [--backend <name>] [MODULE ...]
```

The runner is the conformance runner: it checks every back end in the tree, or those `--backend`
names, one after another, and knows nothing of an output language. What it must know of one it
asks the back end's plugin (`rydshift-<name> conformance <command>`, `rydshift_ir`'s
`plugin/conformance.rs`): `describe` says how the output is laid out, how an entry is named, the
header a generated panic writes, whether a panic's location is reported (`PanicLocations`: where
it is, the runner holds the location and the header to Rust's, the OS thread id apart), the
platforms whose bindings the output calls (a suite of another platform's, `Suite::platform`, is not
built for it) and which suites are built again with
which settings, each run or only checked (`StrategyRun`: Swift's builds for iOS and Mac Catalyst
are checked); `prepare`
readies what the output runs on; `check` checks a build's output; `run-entry` and `run-binary`
become the process that runs it; `identical` compares two builds. Everything it builds goes under
`target/conformance/<back end>/`.

It compiles each fixture package once into an emptied output directory and fails the suite when
the build's exit status and the files it wrote disagree. It has the back end check the output
(for TypeScript, a type-check with TypeScript 7, `strict`, `noUncheckedIndexedAccess`,
`exactOptionalPropertyTypes`, against the language's own library and nothing of a platform, the
two globals the module that loads an island names declared in
`rydshift_typescript/conformance/globals.d.ts`), then runs every entry natively and through the
back end, several at a time, and compares stdout and stderr byte for byte, the exit code, and
the message of the panic that ended the run, which each side writes to a file of its own. A suite
of a platform's bindings (`Run::Expected`) is held to its `expected/` in place of a native run,
which lists its entries too. With
no modules named, it also builds a package that has no `rydshift.toml` again with `--islands`
and has the back end judge the two builds (`test_runner/identity.rs`; for TypeScript the same
files, but for the kernels they call in place of the port), and builds `fixtures_dependent`
again with `fixtures_dependency_base` packaged by `rydshift package` and named by a registry
(`test_runner/published.rs`): the TypeScript check finds the package through tsconfig `paths`
and Deno through an import map, and every entry and binary is run again.

With no modules named, it checks that every program in `fixtures/fail/` is rejected with
exactly the diagnostics its comments name, each at the line of its comment:

- `//~ ERROR <text>`: an error whose message contains the text, at this line.
- `//~^ ERROR <text>`: the same one line up; each further `^` is one line higher.
- `//~? ERROR <text>`: an error with no location.
- `HELP` in place of `ERROR`: a help note on the error found there.

An error nothing expects fails the fixture, and so does a compiler crash. A package that
`test_runner/published.rs` lists is built against some of its dependencies packaged and named by
a registry, or is packaged with `rydshift package` in place of being built. A reject fixture is
a single file, which may start with `//@ flags: --islands` or `//@ kind: bin` and must leave no
output, or a package directory built through its manifest and its `rydshift.toml`. A fixture
whose expectations are one back end's, worded by it or following from what it expresses, says
so with `//@ backend: <name>`, in the file or in any source of the package, and only that back
end is held to it.

Every `"rydshift: …"` message in the compiler's source is either expected by a reject fixture
or listed in `tooling/tests/diagnostics.txt`, as `internal` (a step met what an earlier one never
hands on) or `environment` (the machine, the toolchain or the build's configuration); the gate in
`tooling/tests/diagnostics.rs` fails on any other, and on a listed one a fixture expects or the
compiler no longer has. A new diagnostic a program can reach gets a reject fixture.

With no modules named, it also builds each package in `fixtures/crates/` through its manifest and
requires the files it writes to be exactly those its `layout/<back end>.txt` lists, one path per
line from the output directory: a crate opted in to islands with nothing set aside, modules in files of
their own, top-level modules named as the root, the binaries and the dependencies, and a library
with binaries.

Each program in `fixtures/src/bin/` is a binary with its own `main`. With no modules named, the
runner runs each natively and through the back end and compares stdout and stderr byte for byte and the
exit status; for a program that panics it compares the panic message in place of stderr.

The parity suite runs under Deno only. The end-to-end check is the vanilla playground, whose
Rust crate wires the page through `rydshift::web`. It compiles the crate, bundles the output
for the browser and drives the page in Chromium, Firefox and WebKit:

```bash
cd playground/vanilla
pixi run deno run -A scripts/transpile.ts
pixi run npx playwright test
pixi run npm run check      # translate, then type-check the specs and the generated code
```

The playground's crate opts in to islands and has an island, which the page loads from
`generated/` and calls: `e2e/islands.spec.ts` is the one check that an island runs in a
browser.

The tests use whatever already answers on port 3000 and start the playground only when
nothing does, so with another program on that port they run against it.
`PLAYGROUND_PORT=<port>` moves the server and the tests together.

A change to the TypeScript back end or its runtime is not verified until that spec has run; a
change to another back end, its runtime or its platform's bindings is verified by that back end's
own suites and playground, not this one. The SvelteKit playground has a crate of its own, a
widget a component hands its element to, and a smaller spec in the same three engines:

```bash
cd playground/sveltekit
pixi run npm run test       # translate, then unit tests
pixi run npm run test:e2e   # build, then the browser spec
```

## Conventions

- **Parity is the gold standard.** A fixture states behavior by printing it; a
  case that must panic is its own `panic_case_*` entry.
- **Reject, never approximate.** An unsupported construct is an error at the most
  precise span available (`Resolver::error`, or `TsCodegen::error` in the TypeScript back
  end, which reports through `Diagnostics`); never emit `undefined` or a guess. A construct
  that an output language may have no exact form for (raw memory, layout, SIMD, inline
  assembly, foreign code) is a `Need`. Which needs a language expresses is the back end's
  to say, never the resolver's: classification finds every need before resolution, and
  selection sets the item aside, with every item whose body it is written in, since
  nothing outside that body can name it. A set-aside item is never resolved, so nothing
  else in it is reported. Where the back end has no islands for the build, a set-aside
  item is an error, reported once per need per item and worded by the back end (for
  TypeScript, by whether the build opted in to islands). A need the back end expresses is
  resolved as any construct is; any other met during resolution is a defect of the
  classifier and is reported as one.
- **An island function is exactly the function.** The outermost set-aside item is reached
  through an export when it is a function of a module or a method of an impl, not generic,
  not `async`, in a module that is source the export can be written into, and takes and
  gives values that cross. One value of the machine each way crosses as itself (`bool`,
  `char`, integers to 64 bits, floats). Where the island shares the program's memory
  (`IslandHost::memory`: the Swift back end's, linked into the program), a `&[T]` or `&mut [T]`
  of those but 128-bit integers, and a `&str`, cross as where their elements start and how many
  there are, in a function all of whose values cross as themselves: the export borrows the
  program's own elements (`shim.rs`), and what it changes is changed in place, also before a
  panic. A WebAssembly island has a memory of its own, so a slice crosses to it as bytes, and so
  does every value of a function that has any other. Otherwise everything crosses as bytes:
  those, 128-bit integers, `String`, `Vec`, arrays, tuples to eight fields, `Option`, `Result`, `Box`, and
  a struct or an enum of the crate that is not generic, has no destructor and is made of
  the same. A parameter may borrow: `&T`, `&str`, `&[T]`, and those under options and
  tuples; the export holds what is borrowed and lends it for the call, so a borrow for
  `'static` does not cross. A parameter may be
  `&mut T` or `&mut [T]` itself: crossing as bytes, what it borrows is written back when the
  call ends, also when it ends in a panic, and read into the place that was lent before the panic goes on
  (`Island.sendChanging`). A struct, an enum or a union with a need of its own keeps its
  values in the island when it is not `Copy`, not generic and declared in a module: the
  generated code holds each by a handle (`Representation::Opaque`, `Island.handle`), and the
  island drops it through a drop export when the generated code lets go of it (`Island.release`),
  running its destructor there. Whatever reads or builds its fields or tells its variants
  apart is set aside with it (`representations`); a handle crosses as `T`, `&T` or `&mut T`,
  and comes back as `T`, `&T`, or inside an `Option` or a `Result`. A `&mut Formatter`
  crosses as its options (`wire/format.rs`, `Island.formatter`): the island formats with a
  formatter made from them, which the standard library offers only with the
  `formatting_options` feature, so every island session turns it on with `-Zcrate-attr`, and
  what it wrote is written back after the call, however the call ends (`Island.formatted`). The impls of traits for
  such a type that nothing translated has a value of, and every such type's destructor, are
  the island's alone (`select/kept.rs`). What is given back
  may borrow at any depth, and not mutably. What crosses is decided on rustc's
  types in `resolve/classify/crossing/` and written as a codec from the IR's types in
  `rydshift_typescript/src/island/wire.rs`: a type added to one is added to the other, to the
  two halves of the codec and to `corpus.txt`. Anything else is
  an error that names the item and the reason (`CannotCross`), unless nothing translated
  can reach the item: a private function, method of a type's own impl, constant or static
  that only set-aside items name is compiled into the island with them and needs no export
  (`Reach`), and so is any item, set aside or not, that only set-aside items name: code only
  an island uses is never translated. A static that holds state (`mut`, thread-local, the key of a
  `thread_local!`, or not `Freeze`) and that both sides reach is an error, since each would hold its own copy. A
  set-aside item is never silently absent otherwise. `usize` and `isize` do not cross while the island's pointers are not as
  wide as the ones the crate was analysed with. A layout query whose answer in the island
  is not the answer of the analysis stops the island's build at the query: both sessions
  gather what each query learns (`resolve/classify/layout.rs`) and the island's compares.
  What is written into the crate never moves a line of it: an export goes at the end of a
  file, or on the line of a module's closing brace, and a function that reads its caller's
  location cannot be an island. What is written names no type: an export's held values and
  a codec's fields are whatever the function and the type declare, so a private type in a
  private module crosses like any other.
- **No source file over 500 lines.** A file that would pass it becomes a directory
  module with one concern per file. A class is not split: one runtime file is over the limit
  for that reason, `mirror/typescript/src/iter/iter.ts`, the iterator and the adapters that
  extend it. A fixture is one program and stays one file. What a generator writes, as its first
  lines say, is not held to it: the limit is a rule of code written by hand.
- **Names are enums, not strings.** A std path, a runtime namespace or a member name
  is parsed into an enum variant once, at the boundary, and matched as a variant
  after that. No raw string comparisons after the boundary.
- **Comparisons are Rust's, call for call.** A standard function calls a type's comparison
  methods in Rust's order and by the method Rust calls (`lt`, `le`, `partial_cmp`, `cmp`), so a
  record of `PartialOrd` carries a type's own `lt`, `le`, `gt` and `ge` and one of `Ord` its
  own `max`, `min` and `clamp`, and the runtime's `Cmp.lt` and the others call them where they
  are. The sorts are ports of Rust's (`mirror/typescript/src/slice/sort/`), which choose how
  they compare by the layout of what they sort: its size and whether it is `Copy` and
  `Freeze` (`rydshift_ir/src/layout.rs`). A layout also carries the type's name, as rustc writes it, which
  `PhantomData`'s `Debug` writes, so generic code is handed it the same way. Each call, and each proof of a local impl, names a site of the
  crate's `Layouts`; once every body is resolved, `resolve/layouts/` settles what each site
  hands on: the layout where the type is known, and otherwise a layout its function or impl is
  handed, since a generic item needs the layouts of the types built from its parameters that
  its sites demand and its callers, or whoever builds its impl's record, hand them. A crate that
  calls a linked one rebuilds what it needs from what that crate wrote (`PortableType`). A
  trait's method cannot be handed one built from its own type parameters, nor a destructor any:
  both are errors where a sort reads it. A hash map reads the size of its entries only to grow
  as std's does, so where nothing can hand it that need is `Unknown` and the map grows as for
  entries of four bytes or more.
- **Cleanup aborts as Rust's does.** Every `finally` the back end writes runs through
  `TsCodegen::cleanup`: while a panic passes through it, its drops run through the runtime's
  `unwinding`, and one that panics there aborts the process (`SIGABRT`, after
  `thread caused non-unwinding panic. aborting.`). A sequence of drops goes on after one that
  panics (`TsCodegen::continuing`, the runtime's `dropEach`), the rest run as the panic unwinds.
  The runtime's own cleanup does the same through `withCleanup` and `unwinding`. What runs as a
  panic unwinds is panicking (the runtime's `panicking`, which is `thread::panicking`, set by
  `unwinding` and between `continued` and `continueUnwinding`, never for a dropped future), so a
  `Mutex`, or an `RwLock` through its write guard, is poisoned as Rust's is: by a guard given
  while no panic unwound that drops as one does. A `PoisonError` and a `TryLockError` hold the
  guard, which their drop gives back.
- **Std coverage** is an item in `rydshift_ir/src/std_item/`, parsed from its definition path, what the
  back end generates for it in `rydshift_typescript/src/calls/`, and a runtime implementation in
  `mirror/typescript` with its own tests. A family whose members all become the same kind
  of call is one table (`named_methods!`, `parsed_items!`), not a match arm per member. Every
  enum of `std_item/` is `non_exhaustive` to a back end outside the repository, which rejects
  an item it does not know at its span; the driver and the back ends in it turn on
  `rydshift_ir`'s `exhaustive` feature and match every item, with no wildcard arm.
- **Rust:** `cargo fmt`, and `cargo clippy --workspace --all-targets
  --all-features -- -D warnings` must pass, fixtures included. The compiler, the tooling and
  the `mirror` crate inherit the workspace's `[workspace.lints]`: no `unsafe`, no `unwrap`,
  `expect`, `panic!`, `todo!`, `unimplemented!` or indexing outside tests (`clippy.toml`
  allows those in them), no lossy or sign-changing `as` cast, no `allow` attribute, and no
  integer arithmetic that does not say how it overflows: `checked_*` where overflow is a
  failure, `saturating_*` or `wrapping_*` where that is what is meant, and iterators where the
  arithmetic only walked a range. A failure a function can meet is returned, a test helper's
  too. The fixtures, whose panics,
  indexing and `dbg!` are what they test, and the kernel and island crates, which export
  through `no_mangle`, keep tables of their own.
- **TypeScript:** the runtime must build with `pixi run build:mirror` and pass
  `pixi run test:mirror`.
