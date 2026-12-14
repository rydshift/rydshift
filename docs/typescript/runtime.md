# The runtime

## How the runtime is laid out

`@rydshift/mirror`, the runtime the generated code imports. Published on JSR, as its sources
(`jsr.json`), which is where a package of generated code imports it from, and on npm, as the `dist/`
that `pixi run build:mirror` builds. Its float functions (`src/num/libm/`) are a port of Rust's `libm`,
the toolchain's own (`tooling/oracles/libm`), which `pixi run test:float` holds it to; nothing in it
is itself WebAssembly. Its sources are one directory per family, named for the family's path in
`std` (`option/`, `cmp/`, `fmt/`, `cell/`, `sync/`, `collections/hash-map/`, `num/integer/`);
`lang/` holds what the language itself needs and no library module does (references, trait objects,
tuples, closures, the trait record types, panics). A family's directory holds its implementation, a
`namespaces/<name>.ts` for each namespace generated code reaches, and an `index.ts` that is the
family's face: it exports each namespace with `export * as`, and the type of what the namespace is
of under that name and `Type` (`Option` and `OptionType`; `FsFile`'s is `FsFileObject`, as
`FsFileType` is a namespace), since the declarations JSR makes of a module keep one export of a
name. The package index exports from the family indexes only, and a module of the runtime's own
imports a type from where it is defined. JSR takes what is exported with its type written out, and
no declaration of another module's or of the platform's. A new item goes in
the directory of its `std` path, never in a catch-all. A namespace (`Vec`, `Option`, `I32`) is a
module of functions, so a bundler keeps only what a program calls. A runtime type (`HashMap`, `Rc`,
`Formatter`) is a class of fields only; what it does is functions of the namespace with its name,
each taking the value first (`HashMap.insert(map, key, value)`).

No namespace exports a function named `then`: a module with one is a promise to whatever awaits it.

## Records and handed values

Slice algorithms are functions of `Vec`; `partitionPoint` uses Rust's binary-search probe sequence,
including the final repeated probe. Read-only byte consumers, including UTF-8 validation and lossy
decoding, accept arrays and mutable slice views and traverse a view without first copying it.

An `Rc`, a `Weak`, a cell, a lock or a guard of a trait object holds the object as its value, as it
holds any other, so generic code reads it as it is. Unsizing one makes it again around the object
(`lang/unsized.ts`): what is made shares the counts, the borrow flag or the lock of what it was made
of, and the object reads and writes its data where that lies. A struct whose last field becomes a
trait object is a view of the struct, whose other fields are read and written there; each view has
the address of what it views. Borrowed map and set
queries use dedicated runtime functions carrying `Borrow<K, Q>` and the query's own `Hash` and
equality or order records; hash tables hash `Q`, not the stored `K`. The `Process` namespace reads
the current Deno or Node process identity and uses the single page identity where no host process
exists. `PartialEq` records also carry whether Rust's `Eq` marker holds, which lets generic `Rc`
comparison select Rust's identity-first specialization. Only the two iterator `Debug` records handed
to a generic `Zip` carry its trusted random-access marker; ordinary formatting records keep their
original shape. `ToOwned` records carry the associated `Owned: Borrow<Self>` record used by
generated generic code, beside the owned value's drop glue.

## Generated modules

The numeric modules (`src/num/integer/namespaces/i8.ts` to `usize.ts`,
`src/num/float/namespaces/f32.ts` and `f64.ts`) are generated: `pixi run generate:numeric` writes
them from `src/num/integer/` and `src/num/float/`, so change those and regenerate. JavaScript
exposes no function code address, so `Mem.functionAddress` assigns each function object a stable
nonzero pointer-sized identity; a function-pointer-to-integer cast then uses the same integer
truncation as every other cast.

`src/char/unicode.ts` is generated too: `pixi run generate:unicode` asks Rust's standard library
about every code point and writes what each runtime classifies and maps characters by, so a program
reads text as the Rust it was translated from does, whatever Unicode the JavaScript running it
knows. No function of the runtime asks JavaScript's built-in Unicode tables.

## Thread locals

A `thread_local!` of translated code is a `LocalKey` (`thread/local.ts`) handed its value's glue
where it has any, a `const { .. }` one's value made for a `set` to replace and drop rather than
stand in for: its value is dropped as the main thread ends (`process/main-thread-end.ts`, once
`main` returns or panics), the last made first, and the key gives no value from then on, as Rust's;
an island's main thread ends then too. A panic that ends the main thread has its payload dropped
first, as Rust's runtime drops it, and aborts the process where that drop panics.

## Panics

A panic is a thrown `RustPanic` (`lang/panic.ts`). A program's main thread reports each one as it
begins, as Rust's default hook does, so a panic `catch_unwind` stops is reported too, and
`resume_unwind` reports nothing. Each carries its payload as Rust's `Box<dyn Any + Send>` does: a
`&'static str` where the message formats nothing, a `String` where it does, and the value
`panic_any` or `resume_unwind` is handed, told apart by rustc's identities of `&'static str` and
`String`, which each call is handed (`lang/unwind.ts`). A hook `set_hook` installs is handed each
panic as it begins, with where it began (`PanicHookInfo`, `lang/panic.ts`): the program's own
`panic!`, `panic_any` and assertions hand their location, a `#[track_caller]` function or closure
takes its caller's as its last parameter before its glue (`caller0`, `locations.rs`), and
`Location::caller` is that location.

The runtime's own panics carry the location their call was handed, or their site of the standard
library's, as the program places it (`docs/panic-locations.md`). A caught panic payload carries the
optional dynamic layout that trait-object operations read. Rust's `Layout` is the memory-only
`RustLayout`; `SortLayout` adds the traits, name and identity used when generated collections
operate on an element type. `Location` debug output names its three fields `file`, `line` and
`column`, as the pinned standard library does.
