# Building

What `rydshift build`, `compile` and `package` read and write: configuration, translation decisions, islands, linking, dependencies and the registry.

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
provides) is an error, and so is a crate the package does not have, or for settings at the
workspace's root no package of it has, or `[island]` without the opt-in. A library and a binary of one package may share a crate name, and a path that begins with it is of either: it is refused where neither has what it names (`driver/unnamed.rs`). `jobs` is how many crates the island's build compiles at once, its cargo's
`--jobs`, which is cargo's own count when it is absent: an optimized compilation of a large crate
takes several times the memory its analysis does, so a machine that analyses two crates at once
may compile only one. It changes nothing the analysis keeps. Unknown keys are errors.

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
host the panic's message before it traps. Swift output under an abort links the runtime written
for one (`mirror/swift-aborting`, released as `mirror-swift-aborting`), which throws no
panic, and so throws none itself; its output names that runtime in `runtime.txt`, which the
conformance runner builds against and a package `rydshift package` writes depends on. What an item is translated with of the decisions a
narrower scope can set is `rydshift_ir::decisions::Decided`, which `Decisions` keeps for the
crate and every item that differs, a back end's own as they are written (`Chosen`), and the
TypeScript back end reads it into its own strategies once (`rydshift_typescript/src/decisions.rs`)
and through `TsCodegen::decided`. TypeScript declares `f32`, `exact` or `f64`, where an `f32`'s
arithmetic, casts and operator records are not rounded; `formatting`, `exact` or `template`, where
`format_args!` is one template literal (`rydshift_typescript/src/format/template.rs`): the array of
arguments the macro binds to a local is kept for it (`keeps_template_arguments`) in place of
being emitted, and a placeholder the template cannot write is inserted after the exact formatter
writes it; `holding`, how integers are held (below); `imports`, `ts` (the default), `js` or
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

Whether a program reads a `String`'s capacity is no setting: it is what its code does. Each
crate of the package decides it from its own code and what the crates it links say their code
reads (`CapacityReads`, in `Resolved::generate`) and says so in its reach (`Found`,
`pipeline/settled.rs`); where the package's binary reads it and its library, analysed first, could
not see that, the build analyses the package's crates again, told what the program decides
(`Told`), and generates the dependencies told the same (`driver/build/package.rs`,
`driver/dependencies.rs`). A test builds a program as one that reads it with
`RYDSHIFT_STRING_CAPACITY` set.

Which shared references keep where they lie is decided for the program the same way. A crate that
reads the address of a reference to a type holds every such reference as TypeScript's `Ref` or
Swift's `MutRef`, and every other crate the build generates does too, so a reference inside what a
call, a field or a trait's method takes and gives is one value on either side and lies where it
did. A crate is generated taking the crates of the program it links to keep what it keeps, the
dependencies are generated with what every crate of the package keeps until none adds to it, and a
crate of the package is analysed again only where its generation asked about a type another added
(`Asked`, `rydshift_ir/src/places/asked.rs`). A published translation was generated before, and
keeps its own. One that holds a reference as the value where the program keeps its place, in a field
of its types, in what its traits' methods take and give or in what it calls a callable with, is
generated from its source in place of the package, with every published translation that links it
(`rydshift_ir/src/places/unconverted.rs`, `driver/build/sourced.rs`), and the build notes it; a
library that is itself packaged imports it and is refused.

How a TypeScript program holds its integers is `holding` (`IntegerHolding`). Under `bigint`,
`isize` and `usize` are bigints (the runtime's `UsizeWide` and `IsizeWide`), and the runtime still
counts in numbers. Under the default `exact`, pointer-sized integers are numbers while they are
safe integers and canonical bigints otherwise. Under `number`, the 64- and 128-bit integers and the
pointer-sized ones are numbers (`U64Number`, `I128Number`, `UsizeNumber`: exact up to 2^53, each
bound the power of two nearest it), and the runtime
still holds them as bigints. The resolver notes where the signature of each standard function a
call reaches has an integer of its own (`resolve/crossing.rs`: in its parameters, its output, the
closures it calls and the items of the iterator it makes), whatever the back end, and wraps the
call's arguments and value in `IntegerCrossing` with where they are. Before it generates, the back
end keeps only the sites the program holds otherwise than the runtime
(`rydshift_typescript/src/lowering.rs`, over `rydshift_ir`'s `walk.rs`), and converts each through
the runtime's `IntegerCrossing` (`rydshift_typescript/src/calls/crossing.rs`). An integer that reaches a
standard function as a type parameter is the program's own and crosses as it is. What no signature
shows is handled where it is generated: an index the runtime reads (`runtime_index`), a record of
the crate's iterator handed to the runtime (`fromRecordWide`) and a hasher of the crate's
(`ofWide`). The iterators that count in the program's integers themselves keep the iterator
they are (`enumerateWide`, `charIndicesWide`, `matchIndicesWide`, `rmatchIndicesWide`), so its
`Debug` and every method are its own; any other iterator whose items a signature names crosses by
mapping it.
A registry entry says how its translation holds them, and a program imports only one held alike.
The runner builds `fixtures` a second time under `holding = "bigint"`, again with `imports = "js"` and
`runtime` named otherwise, which Deno runs with sloppy imports: the strategies the back end's
conformance description lists (`rydshift_typescript/src/conformance/mod.rs`).

With the opt-in, a library with functions set aside is compiled a second time, by rustc for
the target its back end describes (`IslandHost`), or its threaded one when anything set aside
runs threads (an island that holds several crates' is compiled for threads when any of theirs
is). For TypeScript that is `wasm64-wasip1`, or `wasm64-wasip1-threads`, into
`<dir>/<crate>.wasm`: WASI with a memory addressed by 64 bits, so a pointer is as wide in the
island as where the crate is analysed and a `usize` is one value on both sides. The generated
`<dir>/<crate>.island.ts` loads it and every module with a binding imports that. Rustc has no such
target, so the back end names the 32-bit one it widens (`IslandTarget::widens`) and the driver
makes the rest (`driver/island/toolchain/`): the target's specification, wasi-libc built for it
from a fork that supports 64-bit memory with what that fork lacks for threads applied, LLVM's
WebAssembly unwinder, and the standard library, its bindings of WASI made as wide as a pointer,
compiled once for each way a program panics into a sysroot of its own, with `proc_macro`, which a
crate may link though no macro runs. The first island build
of each rustc makes them, which needs the network, `git`, `cmake`, a clang that targets
WebAssembly and LLVM's archiver (`RYDSHIFT_CLANG`, `RYDSHIFT_LLVM_AR` and `RYDSHIFT_LLVM_RANLIB`
name others), takes no `CFLAGS`, `LDFLAGS` or the like of the environment, which are the
machine's own, and keeps them under the launcher's home, or in `RYDSHIFT_ISLAND_TOOLCHAIN`, in a
directory named for the rustc and for the sources they are made of, so a new pin makes them
again. libunwind is pinned to the release of the clang the repository's pixi environment pins,
23.1.4, whose unwinder defines the tag the compiler's exceptions throw; a clang that predates it
defines the tag in each object instead, which the unwinder's definition takes the place of. Each
is made in a directory of its own and put in place whole. `rydshift island-toolchain --backend
<name> --out <file>` makes them and writes where they are. The island's second run is `cargo
rustc --lib --crate-type cdylib` against that sysroot with the flags of the build's panic
strategy, through the same wrapper. For Swift it is the host's own target, a static library: the
driver makes it of rustc's specification of the target, named for its atomics, and compiles the
standard library with the driver's hash tables for it once for each way a program panics, against
the machine's own C library, which needs no network. An island is always optimized (`opt-level = 3`), the standard
library compiled for it too, with the overflow checks and debug assertions of the profile the
crate was analysed with: run time is worth more than build time. The panic strategy's flags, and
the sysroot of a target rustc lacks, join `CARGO_ENCODED_RUSTFLAGS` when the build has flags
there or in `RUSTFLAGS`, whose flags are encoded as cargo splits them, so a path with a space in
it stays one flag; they are a `build.rustflags` configuration otherwise. The result is
refused unless it exports every island function, takes nothing its host does not provide
and can unwind, which the back end checks. It links with `--allow-undefined`, so a function the crate declares in an
`extern` block and nothing defines becomes an import, and an import its host does not provide
is reported where the crate declares it (`classify/foreign.rs`). getrandom 0.2, 0.3 and 0.4 read
WASI's `random_get` on the 32-bit target alone and have no backend for the widened one, so the
island's copy of each is given one that reads it as that version's backend of the 32-bit target
does, through its own hook: 0.2's `custom` feature, 0.3's `custom` backend, and 0.4's
`extern_impl`, since its `custom` backend calls the symbol 0.3's does
(`driver/island/random.rs`). When a crate's island cannot be built, every file generated for the
crate is removed (`Manifest::output`): none of it can run without the island.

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
to), one for each file, back end and output directory, so compilations of one file run at once
apart, and builds the island from it the same way, in a target directory of the package's own:
building an island empties the directory of its target first, which no other compilation may
be building in.

A library crate's root module is `<dir>/index.ts` and its module `a::b` is `<dir>/a/b.ts`.
A binary crate's is `<dir>/bin/<name>.ts`, which ends by running `main` through the runtime's
`Process`, with its modules under `<dir>/bin/<name>/`. A dependency's modules are laid out as a
library's under `<dir>/deps/<crate>-<version>-<stable-crate-key>/`, so two instances of one
package version from different sources or feature graphs stay apart. A library's top-level module whose name,
without its trailing underscores, is `index`, `bin` or `deps` takes one more underscore
(`rydshift_typescript/src/paths.rs`), so nothing two crates write is the same file. The runner
finds a module's file by the layout the back end describes (`rydshift_ir`'s
`plugin/conformance.rs`), which follows the same rule.

What a library re-exports (`pub use`, `pub extern crate`) is in the output at the path Rust gives
it, for whoever imports the output; translated code names every item where it is declared
(`resolve/reexports.rs`, `rydshift_ir`'s `reexport.rs`). A module gives each item it re-exports
under the name it gives it, and a module it re-exports is a module of its own at its path: another
path of the crate's module, or each public item of the linked crate's. Re-exporting an item of a
dependency reaches it, with the public functions and constants of its type's own impls. One that
cannot be translated is an error where it is re-exported by name, and is left out of a module or a
glob that holds it. An item of the standard library is the runtime's, and is not re-exported; nor is
a macro, which is expanded where it is called. A dependency's own re-exports are not written. In
TypeScript each is an `export … from` the module that declares it, where a constant or a static is
the function that gives its value (`GREETING()`); in Swift a type, a trait and a module of the
crate's is a `typealias`, a function calls the one it stands for, and a constant reads it.

An id of the IR names the crate it is of by rustc's `StableCrateId` (`CrateKey`), and an
index in it. Each crate's session writes its resolved IR under the build's target directory
(`RYDSHIFT_LINKS`, per crate key: the file a crate that links it reads first, the records of its
items and of the types and proofs they share, where each shared value is among the records, and
its functions' bodies), and the session of each crate that depends on it, which cargo runs after
it, links the crates it depends on: their items keep their ids and are found by their keys,
`Crate.linked` holds them, named as each names them and never generated again, and the crate
imports them from where each is generated. The analysis reads a linked item where it names it,
as rustc reads a dependency's metadata, and decodes each shared value the first time it meets
it (`link::LinkedItems`); what it asks of every item of a linked crate is a summary the library
writes: its island functions, its opaque types, its types bound to the main thread, the reach
units of its modules, what its code reads of capacities and what each body says of the main
actor. A back end reads every item of a crate it links, since it names them by all of them. A
linked crate's functions are `Code::Declared`, their parameters without their bodies; only the
generation of a dependency after the build reads its bodies (`link::read_crate`). A session writes
out the bodies of each of its own items once the item is resolved (`held::HeldItems`), keeping what
the passes after resolution read of them: the item's reach units, what its code reads of
capacities, what each body says of the main actor and what each closure in it captures. The
generation of a crate of the package reads them back (`link::restore_bodies`). So a session holds
the bodies of one item of its own at a time, and of the crates it links what it names.
A binary links its package's library this way. Whatever decides between translated code and
the standard library's asks `Resolver::is_user`, never `is_local`.

`build` analyses every crate built for the target: cargo runs rydshift as `RUSTC_WRAPPER`
with `--target` set to the host, so build scripts, proc macros and what only they use are
compiled for the host without it, and compiled as they are. A dependency's session keeps its
IR and generates nothing; what cannot be translated in it is kept with the item it is in
(`resolve/deferred.rs`), and an item that uses one fails with it. Each crate of the package
writes what it reaches of its dependencies (`RYDSHIFT_REACH`), and once cargo is done the
driver follows that through the dependencies' IR and generates what is reached, and nothing
else, into `deps/` (`driver/dependencies.rs`). A supported standard operation remains ordinary
retained IR when it is called in a dependency, including when another dependency item calls it.
A crate of the package that uses an item of a dependency that cannot be translated is rejected
there, with the dependency's diagnostics as notes; with the opt-in, what uses one is set aside
instead, in the package and in a dependency alike, and the island, which compiles the dependency
as it is, calls it (`classify::island_callers`). An item with a platform's attribute (`rydshift_tool::web`) is the platform's, whatever crate
declares it: a call of it is the platform's operation wherever it is, and an error where the
back end does not reach the platform.

A dependency the registry has a translation of, for its version, its features and
`CONVENTIONS` (the back end's naming and calling conventions, raised whenever they change),
is still analysed, and imported from its package by the entry's specifier; an item the entry
lists as absent fails where it is reached. The entry names an absent item by its `ItemPath`, its
path from the crate's root with rustc's disambiguators: an item's key is rustc's hash of the
crate's identity too, which cargo makes differently for each profile and dependency graph. The registry is `registry.toml`, built into
rydshift, empty; `RYDSHIFT_REGISTRY` names another. `rydshift package` translates a library,
every item of it that can be, into a package with what its back end describes it to its
registry with (`Codegen::package`: for TypeScript a `jsr.json`, with the crate's license and the runtime's JSR
package among its imports, and `jsr:<name>@<version>` as the specifier by default; everything a
package exports has its type written out, as JSR takes nothing by inference) and its registry entry, and
refuses a library that uses a dependency with no published translation.

A published package's functions take and give a shared reference to a type whose addresses its
code reads (its `Addressed` set, `rydshift_ir/src/places/addressed.rs`) as the place it was made
of, as the package's own code does: TypeScript's `Ref` and Swift's `MutRef` of the value, which
keep where it lies, so `ptr::eq` of two references a caller hands compares their places as Rust
does. Any other shared reference is the value, and TypeScript code that keeps the place converts
what is inside the values that pass a call to such a package
(`rydshift_typescript/src/expressions/calls/given_apart.rs`; Swift's is
`calls/functions/crossed_places.rs`): a reference the package gives back inside another value
refuses to say where it lies. The entry carries the set as `addressed`, JSON
of `places::PublishedAddressed`: its types as the publishing build numbered their items, and
each item by its crate's name and its `ItemPath`, since an item's key changes with the crate's
identity, which cargo gives anew for each build. A build that imports the package names each
item by its own id of it (`Type::rekeyed`, which names again the items of a constant a type
carries too: the expression that builds or computes it and its `ConstKey`) where its
session analyses the dependency, and keeps
the set beside the dependency's IR, where the crates that link it read it
(`driver/published_addresses.rs`); an item two crates of one name both have a path of is named
by neither, and the build stops.
JavaScript that calls the package hands a `Ref` where its signature names one.

A package of a library with island functions has the library's island beside its code, for a
program with no island of its own. A package rydshift builds that links one holds all of its island
functions in its own island, whatever it calls of them, as the package's code calls any: a program
has one copy of each static. The exports of an island are named by their crate's identity
(`Origin::identity`), which for a published crate is its name and version, so the package's code
finds them in either island. In TypeScript the island of a library tells the runtime which packages
it holds before their modules load, and a binary's island is every package's
(`mirror/typescript/src/island/island.ts`). In Swift a program links its own island in place of the
package's archive.

With the opt-in, a dependency's functions set aside are compiled into the island of the
package's crate that reaches them, which is the program's island: a crate that links a
dependency with island functions has an island even with none of its own, the driver hands the
island build a manifest for each dependency whose island functions are reached, and the island
session writes its exports into the dependency's source as rustc reads it. A dependency whose
generated code only lets go of values the island holds, through their drop glue, reaches none of
its island functions: its manifest holds only the exports that drop and copy those values
(`Built::Releasing`), since the source its island functions were read from may be another
target's than the island's, as mio's is read for Linux's epoll and compiled for WASI. The island
may lack one of those exports: a type it does not compile has no value to let go of. A dependency's
generated code loads the program's island under its own key, and `Island.load` gives every
crate that loads one address the same instance, so a program has one copy of each static.

`rust-toolchain.toml` pins the nightly with its `rustc-dev` component. rydshift
uses `rustc_private`, so bumping the pin can require changes wherever compiler
APIs moved, and in `resolve/format.rs` if the `format_args!` template encoding changed.

## Building a workspace

`build --workspace` builds every package of the workspace that has a library or a binary, but those
`--exclude` names, each into `<out>/<package>` and by default under `rydshift/workspace/<backend>/`.
Each is translated as a build of it alone with `-p` translates it, its dependencies with the features
it asks of them: one feature more can be what no output language has. What the packages depend on is
shared as cargo shares it. A dependency is analysed once for each set of features the packages have
it with, and compiled once for each besides for every target an island of the workspace has. A build
script or a procedural macro is compiled once for the analysis and the islands together, as both give
the host the same profile. Packages built in turn with `-p` share the same, with each other and with
a build of the workspace.

A library other members depend on is two things: a crate of its own package, whose generated code
is the package's, and a dependency, whose IR keeps more in the island for the crates that link it.
It is analysed as each, once, and so compiled into islands as each, once. Cargo tells the two apart
by a flag no code reads on the crates of the package a run is for (`driver/roles.rs`), so neither
replaces the other, and a package built after another discards nothing of it.

The islands are built once every package is analysed. What any of them writes into a dependency is
written into it together (`driver/island/shared.rs`), so it is compiled once, and an island exports
of it only the functions of crates it holds (`island/exports.rs`), which leaves its linker to drop
the rest. A dependency two packages have with other features is two crates, each with what the
packages that link it write into it: the sessions of a package's islands are told what is written
into each crate that package links, and each says beside cargo's unit what it wrote and the features
it had, by which a build knows the units it can keep (`island/units.rs`).

## Resuming a build

A build that stopped, at an error, a kill or a timeout, goes on from the crates it finished when it
is run again (`driver/resume.rs`). What an analysis is valid for is recorded beside its directory,
in `<target dir>/rydshift/cache/`, before any crate is analysed there, so what cargo counts as done
in it was done under that record.

- A dependency is analysed again when its source changes, or when the sources the analysis is
  compiled from, what the back end says it can do, the opt-in, `[translation]` or the registry do. The driver's build script hashes those sources without their comments, and without
  what runs around the analysis: the build itself and the island's (`build/sources.rs`).
- A crate of a package is analysed and generated again when its source or anything it depends on
  changes, or when `[island]` does or the driver or the back end is rebuilt. Each keeps its
  generated code in the directory, under its package's name, which a build copies to where it
  writes, so a library is kept when a binary after it fails. Cargo keeps a unit for each set of
  features and dependencies a crate was built with, and the package the code of the last, so a unit
  that did not make that code is run again (`driver/build/check.rs`).
- An island is compiled crate by crate, each kept as soon as it is done, and a built island is
  kept while nothing it is made of changes (`island/cache.rs`, `island/units.rs`).

A crate that was being analysed or compiled when the build stopped starts over.
