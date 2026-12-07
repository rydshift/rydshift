# The Swift back end

What generated Swift looks like, and how each construct of Rust is lowered. The runtime it stands
on is `docs/swift-runtime.md`.

- `types.md`: structs, enums, references, places and slices.
- `standard.md`: the witnesses of the standard library's traits, and `Cow`.
- `witnesses.md`: the witnesses of impls, and associated types.
- `objects.md`: trait objects.
- `layouts.md`: const parameters, and the layouts generic code is handed.
- `functions.md`: functions as values, closures and function pointers.
- `crossings.md`: values the two sides of a call hold in different forms.
- `iterators.md`: loops and iterators.
- `drops.md`: drop glue, and what owns a value until it is dropped.
- `operations.md`: operators, patterns, ranges, conversions, numbers and time.
- `async.md`: async bodies and futures.
- `panics.md`: programs that abort, and unwind safety.
- `threads.md`: threads, input and output, and addresses.
- `islands.md`: native islands.
- `apple.md`: how it reaches Apple's platforms.

## Modules and crates

The Swift back end, and its plugin, `rydshift-swift` (`main.rs`). The only code that knows what
generated Swift looks like or what `RydshiftMirror` declares (`runtime.rs`). `swift/` is its syntax
tree and printer; `body/` lowers a function's body, each expression as a value or into where its
value goes (`Dest`), Rust's expression blocks, `if`s, `match`es and loops becoming Swift statements,
and what an expression statement declares a `do` of its own, as its temporaries end with it (Swift
type-checks a scope of many locals in quadratic time); `calls/` generates std calls by family.

Rust's `crate::a::b` is Swift's `crate.a.b`: each module is a caseless enum its file declares in its
parent, so nested modules' files are named by their path joined with dots, since a Swift module
rejects two files of one name, and each module above one generated is generated, empty where nothing
of it is reached; an item of a module whose name an earlier one of it has, as two declared in the
bodies of different functions may, or a module inside it has, as Rust's function beside a module of
its name, takes the first numbered form of its name none of the module's has (`index.rs`). Each crate is a Swift module of its own: a dependency's files are under
`deps/<directory>/`, its module named for the directory (`paths.rs`), and a file imports the module
of each crate it names (`index.rs`); the conformance check compiles each dependency before the
library, each after those it imports (`conformance/dependencies.rs`).

A library packaged with `rydshift package` is a SwiftPM package (`package.rs`: a `Package.swift` of
one static library, on the runtime's package by its repository, `rydshift/mirror-swift`, and the
runtime's platforms), whose module is named for its registry name (`Rydshift_<name>`, `paths.rs`'s
`package_module`), which code importing a published crate imports, and which the check compiles from
each `--package` it is handed.

## Programs

A local is a Swift variable where Rust changes it as itself (`assigned.rs`). A binary's root file
declares the program's `@main` (`entry.rs`), which runs `main` through the runtime's `Process` and
ends the process by what it gives, as Rust's `Termination` impls do. An inherent impl of a
dependency generates only the functions the package reaches of it.

## Checking

`conformance/` answers the conformance runner: it refuses a Swift older than 6.4, which
`.swift-version` pins for swiftly, builds the runtime with SwiftPM and finds it where SwiftPM says,
compiles a build's library and each dependency as a Swift module with `swiftc -O`, file by file in
batches on every core (a whole-module build runs the SIL optimizer on one thread, and the suite's
library outgrows the build's time that way), its entries into one program that runs each by name and
each binary into its own with `swiftc -O -wmo`, and fails on any warning but `unreachable_code`,
Swift's report of a branch of the Rust program that its constants make dead. A build for iOS or Mac
Catalyst is only checked (`conformance/platform.rs`): the runtime's modules are built for the
platform's target and the library type-checked against them.
