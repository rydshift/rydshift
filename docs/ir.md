# The IR

`rydshift_ir`: the contract a back end implements, and island selection.

## `rydshift_ir/`

The Rydshift IR, the contract a back end implements, and island selection.
Every site that may panic carries where Rust reports the panic (`symbol.rs`: `PanicLocation`,
`CallerLocation`, `Crate::source_files`; `Call::caller` where the callee is `#[track_caller]`,
and the `caller` of a checked operator or index), which the driver computes as rustc's
`span_as_caller_location` does (`resolve/spans.rs`).
Stable Rust: it knows neither rustc nor any output language, and depends on `serde` and on
the text of `mirror/island`'s sources.
  - `src/`: the IR at the crate's root. Owned data, independent of rustc and of any output
    language. `std_item/` holds the std library's items as enums, one file per family;
    `std_item/ownership.rs` says what each can drop inside the library. A type is substituted
    by one walk, `Type::replaced` and `Type::with_parameters` (`types/replace.rs`), which every
    back end uses, so a projection, a function's types and a trait object's are reached as the
    rest are. A type of the crate's lists the projections its fields name (`Adt::projections`,
    as `Fuse<I>` names `<I as Iterator>::Item`), and a `Type::Adt` holds each, normalized where
    the type is named, after its type arguments; a field's type at a value's arguments is
    `Adt::field_type`. A `TraitObject` holds its trait's type arguments after `Self` beside the
    associated types it fixes, so `dyn Convert<u64>` and `dyn Convert<u8>` are two types. An ADT
    type also carries its const arguments, including parameters and structural constants, so
    drop glue and witness selection preserve the instantiation being handled. `host/` is what the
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

`StdTrait::UnwindSafe` and `StdTrait::RefUnwindSafe` are marker traits, selected through rustc's
diagnostic items and represented without a run-time record. `StdType::AssertUnwindSafe` is the
one-field standard type; its constructor and field remain explicit in the IR so a back end can
preserve its dereference, callable, formatting, default and future behavior.
`StdItem::Layout` names the standard memory-layout queries and `StdType::Layout` their size and
alignment result. A trait-object coercion carries its concrete `LayoutSite`, preserving the
dynamic metadata that `size_of_val` and `align_of_val` read after unsizing.
The standard conversion errors are distinct IR types, including `TryFromCharError` for a checked
conversion from `char` to an integer and `CharTryFromError` for one from `u32` to `char`.
`MaybeUninit::new`, `Box::new_uninit` and `Box::write` are explicit standard items. Back ends
may erase their storage wrappers, but keep the distinction that an initialized value inside
`MaybeUninit` acquires no drop glue.
