# Testing

The conformance runner, the fixtures, the oracles that hold the runtimes to Rust's, and the testground's projects.

## Verify

`pixi run verify` runs every check the repository holds itself to as named steps, in order: `fmt`,
`advisories`, `build`, `mirror`, `mirror-swift`, `mirror-swift-aborting`, `parity`, `snapshots`,
`clippy` and `unit` (`tooling/cli/src/verify/`). It formats the code, writes what is stale of the
aborting runtime and accepts the generated code's snapshots; `--check` changes nothing and only
reports. `advisories` is `pixi run check:advisories`, cargo-deny over `Cargo.lock` against the
RustSec database, which refuses a yanked release and any warning; what it lets stay is in
`deny.toml`, each with its reason. Each pass happens once: `build` builds the workspace, the
TypeScript runtime, the island probe and the aborting runtime, and every later step runs its task
with `--skip-deps`; the runtime is built with `tsc -b`, so a later build of it is only the check
that it is up to date, and its tests are checked against what that build declares; `parity` runs
every back end in one run of the runner, which runs each native entry and binary once for all of
them; and the unit tests leave out the snapshots (`test = false`), which `snapshots` takes alone,
after the suite. Each run keeps its progress in `.verify/<id>.json`, saved as each step starts and
ends, so a run stopped partway, by a failure or by its process ending, resumes with `--resume [id]`
(the latest by default): every step it did not pass runs again, a parity suite that was stopped
going on where it stopped (`test-runner --resume`) and one that failed running what failed
(`test-runner --failed`). `fmt` and `build` run again too wherever a check is left, so what was
fixed since is built before it is checked, and `snapshots` runs again after `parity` does, as it
compares the code the suite keeps. `--pipeline a,b` runs the steps named, and `--fail-fast` stops at
the first that fails.

`pixi run check:publish` packs every crate that is published, which `verify` has built, lists what
the runtime's npm package holds and checks its JSR package; it takes a clean tree. `pixi run bump
<version>` writes the one version of all of them (`tooling/cli/src/versions.rs`), which
`tooling/cli/tests/versions.rs` holds them to. `pixi run release:swift` copies each Swift runtime,
as the last commit has it, into a checkout of its repository in the `rydshift` organization on
GitHub, commits and tags it, and pushes it with `--push`: SwiftPM takes a package from the root of a
repository.

## The conformance runner

Each run records, per back end, what failed: the module, binary or part of each suite's build
(its plain build, published, or a strategy's), and each rejection and layout, in
`target/test-runner/<back end>.failed` (`RYDSHIFT_TEST_RECORD` moves it). A run replaces what
the record says of everything it covered and keeps the rest, and `--failed` runs exactly what it
names again: a part that failed by what belongs to no one module, a build failure or a type
error outside every fixture, is built whole. A run with `--no-run` clears nothing it did not
run. A run keeps its progress as each part of a suite finishes, with what failed and the
generated code of what passed (`target/test-runner/run.progress.json`), so `--resume` runs a stopped
run's own command again and skips every part an earlier session of it finished. `--variant <name>` runs only the builds of each suite it names: `plain`, `published`, or a
strategy's suffix (`bigint`, `js-imports`); `--suite` and module names narrow it further. The
run ends with the parts that took longest. `RYDSHIFT_SWIFTPM_SANDBOX=off` builds the
Swift runtimes without SwiftPM's sandbox, which cannot start inside another one.

Each run also keeps the generated code of each module and binary of a suite's plain build that
matched the native run, in `target/test-runner/<back end>.generated/<package>/`, laid out as the
build's output is and without what is built beside it, replacing what it covered as the
failures' record does, so a targeted run leaves the rest as it was. That
code is held as insta snapshots (`tooling/cli/tests/generated.rs`,
`tooling/cli/tests/snapshots/<back end>/`, `pixi run test:snapshots` after a run): a change to it
that parity cannot see, an extra witness, an allocation or a copy, fails as a diff to review with
`cargo insta review`, and what fails parity has no snapshot taken. Generated names do not depend on
which modules a build holds, so a targeted run writes the code a full one does.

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

It compiles each fixture package once into an emptied output directory and fails the suite when the
build's exit status and the files it wrote disagree. It has the back end check the output (for
TypeScript, a type-check with TypeScript 7, `strict`, `noUncheckedIndexedAccess`,
`exactOptionalPropertyTypes`, against the language's own library and nothing of a platform, the two
globals the module that loads an island names declared in
`rydshift_typescript/conformance/globals.d.ts`), then runs every entry natively, once for every back
end and variant of the run (`natives.rs`), and through the back end, several at a time, each reading
the same three lines on its standard input (`process.rs`), and compares stdout and stderr byte for
byte, the exit code, and the message of the panic that ended the run, which each side writes to a
file of its own. A suite of a platform's bindings (`Run::Expected`) is held to its `expected/` in
place of a native run, which lists its entries too. With no modules named, it also builds a package
that has no `rydshift.toml` again with `--islands` and has the back end judge the two builds
(`test_runner/identity.rs`; for TypeScript the same files, but for the kernels they call in place of
the port), and builds `fixtures_dependent` again with `fixtures_dependency_base` and
`fixtures_dependency_lent` packaged by
`rydshift package` and named by a registry, as it does `fixtures_islands_released` with a crate that
has an island (`test_runner/published.rs`): the TypeScript check finds
the package through tsconfig `paths` and Deno through an import map, and every entry and binary is
run again.

Modules named on the command line are built, checked and run in every build of their suite,
its plain build, published and each strategy's, and nothing else of it is: a change is held to
the build that aborts on a panic, say, without compiling the rest of the suite that way. Where
their build stops at an error in no module named, that error is the suite's.

With no modules named, it checks that every program in `tooling/fixtures/fail/` is rejected with
exactly the diagnostics its comments name, each at the line of its comment; `fail/<name>` on
the command line checks that one alone:

- `//~ ERROR <text>`: an error whose message contains the text, at this line.
- `//~^ ERROR <text>`: the same one line up; each further `^` is one line higher.
- `//~? ERROR <text>`: an error with no location.
- `HELP` in place of `ERROR`: a help note on the error found there.

An error nothing expects fails the fixture, and so does a compiler crash. A package that
`test_runner/published.rs` lists is built against some of its dependencies packaged and named by
a registry, or is packaged with `rydshift package` in place of being built. A reject fixture is
a single file, which may start with `//@ flags: --islands` or `//@ kind: bin` and must leave no
output, and whose island is built under `target/test-runner/compile` (`RYDSHIFT_COMPILE_DIR`), or
a package directory built through its manifest and its `rydshift.toml`. A fixture
whose expectations are one back end's, worded by it or following from what it expresses, says
so with `//@ backend: <name>`, in the file or in any source of the package, and only that back
end is held to it.

Every `"rydshift: …"` message in the compiler's source is either expected by a reject fixture
or listed in `tooling/cli/tests/diagnostics.txt`, as `internal` (a step met what an earlier one
never hands on) or `environment` (the machine, the toolchain or the build's configuration); the gate
in `tooling/cli/tests/diagnostics.rs` fails on any other, and on a listed one a fixture expects or
the compiler no longer has. A new diagnostic a program can reach gets a reject fixture.

With no modules named, it also builds each package in `tooling/fixtures/crates/` through its manifest and
requires the files it writes to be exactly those its `layout/<back end>.txt` lists, one path per
line from the output directory: a crate opted in to islands with nothing set aside, modules in files of
their own, top-level modules named as the root, the binaries and the dependencies, and a library
with binaries.

Each program in `tooling/fixtures/src/bin/` is a binary with its own `main`. With no modules named, the
runner runs each natively and through the back end and compares stdout and stderr byte for byte and the
exit status; for a program that panics it compares the panic message in place of stderr.

With no modules named, it also runs the testground's projects, or those named
`project/<name>` (`test_runner/projects.rs`): programs built as a user's would be and driven
through what a user drives. A project runs for a back end that reaches its platform, on a host
that has what it runs on (`test_runner/host.rs`: Apple's platform is a Mac's alone), and the
record keeps each that failed. The parity suite runs under
Deno only; `project/web` (TypeScript) is the end-to-end check. Its crate,
`tooling/testground/web/`, wires a page through `rydshift::web`: listeners, timers, `fetch`,
storage across a reload, platform exceptions, features only some engines ship, workers and the
values sent to them, a form, and an island with its threads and the float kernels, the one
check that an island runs in a browser. `scripts/transpile.ts` translates it, installs the
runtime from the tarball `npm pack` makes of `mirror/typescript` rather than the workspace's
link, so the bundle reads only what the published package holds, and bundles the output for
the browser. Playwright installs Chromium, Firefox and WebKit where the machine lacks them,
then drives the page in each, served
cross-origin isolated so the island's threads share memory:

```bash
pixi run ./target/debug/test-runner --backend typescript project/web
pixi run deno run -A tooling/testground/web/scripts/transpile.ts   # or build it alone
```

The runner serves the page on a free port (`TESTGROUND_WEB_PORT`). Run by hand, the specs use
port 3000 and whatever already answers there, starting the server only when nothing does.
`project/apple/<destination>` (Swift, on macOS) is an app of `tooling/testground/apple/`,
driven by XCUITest (below).

On Linux, headless WebKit needs libraries a host may lack. The global pixi environment `webkit`
holds them, libmanette from `prefix.dev/rymskip/theedstow`, and `pixi.toml` points
`WEBKIT_LIBRARY_PATH` at its `lib`, which `webkit-launch.ts` starts WebKit with. Only pixi's
environment sets it, so the runner runs through `pixi run` for WebKit to start:

```bash
pixi global install --environment webkit --channel conda-forge --channel https://prefix.dev/rymskip/theedstow \
  gtk4 libgraphene libevent gstreamer gst-plugins-base gst-plugins-bad libavif harfbuzz enchant hyphen libgles libmanette
```

A change to the TypeScript back end or its runtime is not verified until the web project has
run; a change to another back end, its runtime or its platform's bindings is verified by that
back end's own suites and projects.

## `tooling/testground/`

The parity suite: every behavior the fixture packages check, each written once in the smallest
code that shows it, in as few packages as the settings allow, since each package is a build of
its own. A run that names no suite, module or `--failed` runs these and nothing else
(`Config::names_suite`); the fixture packages run when `--suite`, a module name or `--failed`
names them, for a targeted look at one behavior. The first doc line of each source names the
fixture modules and binaries it covers (`//! Covers: fixtures::drop_scopes, fixtures::bin::binary_unit.`,
up to the first name ended by a full stop), and `tooling/cli/tests/coverage.rs` holds every module
and binary of every fixture package to exactly one such line, platform packages apart. A testground
module takes no name of a fixture module, as the runner finds modules by name alone.

`testground` holds what needs no settings of its own, with the runner's strategies (the bigint
holding, `.js` imports, an abort for Swift) built over it; its `kit` module is what the cases
share: values that say when they are made, cloned, compared and dropped, and closures that own one.
Beside it, a package per setting that cannot be scoped to a module, each holding every case of
that setting: `islands/` (islands, threads in the island's memory, and the translation decisions set by
table, attribute and item), `wide_atomics/` (atomics of 128 bits, apart since the island is
compiled for a target whose atomics are as wide as the analysed target's, which may have none
of 128 bits), `islands_released/` (two versions of a crate with island functions, one of them also built
published), `dependent/` (crates from paths,
crates.io and two sources of one name, also built against a published dependency), `decided/`
(UTF-16 strings, and TypeScript's `formatting` and `f32` set by module), `numbers/` (the number
holding with unchecked integers), `wrapping/` (edition 2021 without overflow checks),
`capacity_binary/` (a capacity only the binary reads), `computed_consts/` (constants generic code
computes, under `generic_const_exprs`, which holds the whole crate to the trait solver it needs)
and `abort/` (a workspace whose profile
aborts on a panic).

## `tooling/fixtures/`

The fixture packages: each behavior on its own, run when named. The parity fixtures crate. Each `pub mod` in `src/lib.rs` is a
module whose `pub fn main()` and `pub fn panic_case_*()` are test entries, or whose `pub use`
gives them from a module inside it, on a line for each. An entry may be
an `async fn`: the fixture probe polls its future with a waker that does nothing until it is
ready, and the TypeScript back end's fixture driver (`rydshift_typescript/conformance/driver.ts`)
does the same through the runtime's `Future.drive`.
`fail/` holds programs the compiler must reject, each a single file or a package directory.
`crates/` holds packages that pin the output layout: each lists in its `layout/<back end>.txt`
every file its build writes with that back end. The tables of `docs/capabilities/` say what
each back end is held to (`test_runner/held.rs`): only the modules, binaries, published runs,
reject fixtures, layouts and projects whose row says `held` for it run for it. The runner
refuses to start when a fixture has no row, a row names no fixture, a row's `n/a` disagrees with
what the back end builds, or the README's table of what each back end declares disagrees with
its plugin (a module the command line names that a back end does not run, not held or of a
suite it does not build, is an error where
`--backend` names that back end, and a note in a run of every back end), and its suites are built from a
package of only the modules listed, whose sources are the suite's own, since one module a
back end cannot translate leaves its whole crate unwritten: its private modules, which the
fixture modules share, the fixture modules they reach through `crate::` paths and those its
`rydshift.toml` names (`test_runner/reached.rs`), built and checked beside them, and its
`rydshift.toml` come with them, its dependencies at a path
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
They run on a Mac alone, as only Apple's platforms build `RydshiftApple`; elsewhere the run says
each is not run.
`islands/` is a fixtures package of its own (`fixtures_islands`) whose `rydshift.toml` opts
in to islands: its modules have functions set aside for an island. `wrapping/` is one
(`fixtures_wrapping`) compiled without overflow checks, as a release build is, which the
workspace manifest sets for the package: an integer that overflows wraps there, in the
operators and in what the standard library computes with them (`pow`, `abs`, `sum`, the
operator traits' records), as `#[rustc_inherit_overflow_checks]` makes it in Rust.
`bigint/` (`fixtures_bigint`) holds `isize` and `usize` as bigints, and has values of
them past 2^53. `capacity/` (`fixtures_capacity`) holds the capacity fixtures, and reads a
`String`'s capacity, which makes the TypeScript build hold every string of the program as an
object carrying it; `capacity_binary/` (`fixtures_capacity_binary`) reads one only in its
binary, which makes the build analyse its library again knowing it. `strings/`
(`fixtures_strings`) measures text in UTF-16 code units, which are Rust's bytes wherever it is
ASCII. A package the probe runs is compiled by LLVM
(`.cargo/config.toml`), since the dev profile's Cranelift emits no unwind tables; the gate in
`tooling/cli/tests/unwinding.rs` names one that is not.
`translation/` (`fixtures_translation`) is built
natively with overflow checks and translated with `integers = "wrapping"`, which a module
table, a module attribute and item attributes set back to `checked`: an overflow panics on
both sides only where its scope is read. Its `bounds` module is translated with `bounds = "unchecked"` by its
table, every index in it in range, and one item sets `checked` back. `decided/`
(`fixtures_decided`) sets decisions a back end declares of its own (TypeScript's `formatting`
and `f32`) for a module by its table: a suite names the back end's decisions its settings set
(`Suite::decides`), and only a back end that declares them all (`Description::decisions`)
builds it, as `bigint/`, `numbers/` and `strings/` are TypeScript's `holding` and `strings`.
`wide_atomics/` (`fixtures_wide_atomics`) runs atomics of 128 bits and atomics over type
parameters. TypeScript translates the atomic operations and sets the functions that start
threads aside in the package's island; Swift expresses both directly. A suite names the needs
only a back end that expresses them can build (`Suite::needs`), and only one that does
(`Description::expresses`) builds it. A suite names the facilities of the system it calls
beyond the language (`Suite::facilities`, `rydshift_ir::facility`), and only a back end whose
output reaches them (`Description::facilities`) builds it: `tooling/testground/file_locks/`
(`testground_file_locks`) takes a file's locks, which Swift's system has, and Deno, which runs
TypeScript's output in the runner; Node has none, and refuses each lock as a system without
`flock` does.
`edition2021/` (`fixtures_edition2021`) is of edition 2021, whose temporaries outlive
2024's: a block's tail expression's outlive its locals, an `if let` scrutinee's its `else`.
`dependent/` (`fixtures_dependent`) reaches into `dependency/` and `dependency_base/`, one of
which depends on the other; `dependency_base` has an item that cannot be translated and that
nothing reaches, and a build script. `dependency_lent/` holds references in its types, its traits
and what it calls, which a program that reads where one lies generates from its source though it is
published. `dependency_derive/` is a derive both use, which runs on
the host. `either_two/` is a crate named `either` of a later major version than the one from
crates.io `fixtures_dependent` also uses: two crates of one name in one build. `islands_dependency/` is a dependency of `fixtures_islands` with functions
set aside for an island, and `islands_sealed_dependency/` one with none, whose types only it can
build, so that the codecs a crate's island writes into it are its only island source.
`islands_plain_dependency/` has nothing written into it, so the island compiles it as cargo asks,
and its generic code holds only where traits are proved as stable Rust proves them. `islands_released/` (`fixtures_islands_released`) uses `islands_counted_dependency/`
beside a later version of it, in `tooling/fixture_releases/` as a workspace has one member of a
name, each with statics of its own, and `islands_dependency/`'s module of generic island functions
through `islands_reexporting_module/`, which re-exports it whole. `threads/` (`fixtures_threads`) opts in to islands and runs
threads: a back end that expresses them (Swift) translates them, and for one that does not
(TypeScript) its island is compiled for threads, apart from `fixtures_islands`, whose island
is not.
`abort/` (`fixtures_abort`) is a workspace of its own whose profile aborts on a panic, which
no package of the main workspace can ask for alone: it has binaries only, which the runner
builds natively itself (`Run::Binaries`), and its translation and its island abort because
the profile says so.

## `tooling/`

A directory of the repository's tools, each its own package or script. `cli/` is the crate of
`test-runner`, the conformance runner, `verify`, `fixture-probe` (runs fixture entries
natively) and the generators written in Rust; beside it, `generate-numeric-modules.ts` (writes the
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
seen to do where no data says is in `observed.ts`, which the web testground's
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

## `tooling/testground/apple/`

Apps made from Rust, the Apple projects: `appkit/` on the Mac, `uikit/` on iOS and Mac Catalyst
and `swiftui/` on all three, each a crate translated to a Swift package
(`scripts/transpile.ts <app>`), an Xcode project xcodegen generates from its `project.yml`, and
XCUITests. The runner runs each as `project/apple/<destination>` on macOS, and each runs alone
too (`pixi run apple:test:macos`, `apple:test:ios`, `apple:test:catalyst`, and
`apple:test:swiftui:<macos | ios | catalyst>`).

## `tooling/oracles/std_oracle/`

Rust's own standard library exported for `wasm32`, with the scripts that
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
`FloatText` (`mirror/swift/Oracles/`) to replay, and `float_math_oracle` what Rust's own libm
(`tooling/oracles/libm`) gives of each float function over the inputs `oracle.ts` reads, for
`FloatMath` (`pixi run test:float-swift`). Parity's native run takes the C library's float
functions from `tooling/oracles/reference_math` (the fixture probe links it), so what a module
prints of them is Rust's own libm on every host. Its binary `location_oracle` makes each panic
of the standard library's that is not `#[track_caller]` (overflow in `Sum` and `pow`, capacity
overflow, a sort's order violation, a panic in cleanup, a failed spawn) and writes where Rust
reports it, which depends on the machine that builds (`rust-src` installed or not). Native,
since what a sort does follows the layout of the host the program stands in for, and a panic
must unwind to show what it leaves (`docs/panic-locations.md`). Its binary `errno_oracle`
writes each of the platform's error codes with the `ErrorKind` and the text Rust gives it, which
`pixi run generate:errors` writes into the TypeScript runtime's table for that platform. Its binary `btree_oracle` runs sequences of operations on
`BTreeMap` and `BTreeSet`, with the same comparisons, and writes what each gave, which keys
each comparison compared and which values each drop dropped; `btrees.ts` replays them through
the runtime's B-tree (`collections/btree-map/tree/`). What both oracles share is in
`src/oracle/`, and what their replays share in `comparisons.ts`. The Swift runtime's replays of
the sort and B-tree oracles are `Sorts` and `BTrees` (`mirror/swift/Oracles/`), over what
`Support` has of `comparisons.ts`. Its binary `layout_oracle` writes rustc's size and alignment
of each type `generate-layout-cases.ts` writes (`pixi run generate:layout-cases`: tuples,
arrays, structs and enums of every `repr`, nested over primitives with and without niches, from
a seed `LAYOUT_SEED` can change), and the sizes of an option and of an option of an option of
it, which follow from its niche; the Swift runtime's `Layouts` composes each case's recipe as
generic code composes a layout it is handed parts of (`slice/sort/layout/`), and must agree with
every case (`pixi run test:layouts-swift`), as must the TypeScript runtime's
(`slice/sort/rust-layout.ts` and what composes it, `pixi run test:layouts`). Its binary `vec_oracle` runs sequences of a vector's
operations over elements of each size class (zero-sized, 1, 2, 3, 8 and over 1024 bytes) and
writes the capacity after each, and collects vectors given up mapped to elements of another
layout; the Swift runtime's `Vectors` replays each on its `Vec` and must leave the same
capacities (`pixi run test:vectors-swift`). Its binary `deque_oracle` runs sequences of a deque's
operations, written to wrap its ring and drawn at random, over elements of each size class, and
writes after each the capacity and the lengths of the two slices `as_slices` gives; both runtimes
replay each and must wrap where Rust's ring does (`pixi run test:deques`,
`pixi run test:deques-swift`).
