# Decision catalog: the language

## 5. Decision catalog

"Default" is the strategy a build takes where nothing configures the decision: the
one that keeps exact parity.

### 5.1 Integers and floats

- **Scope:** `i8`..`i128`, `u8`..`u128`, `isize`, `usize`, `f32`, `f64`;
  arithmetic, division, shifts, casts, overflow.
- **Strategies:**
  - `integers = "wrapping"`: `number` for widths up to 32 bits, with results masked to
    the width (`| 0`, `>>> 0`, `Math.imul`), truncating integer division and logical
    shifts for unsigned types. Exact for release-mode Rust.
  - `integers = "checked"`: as `wrapping`, but overflow panics. Exact for debug-mode Rust.
  - `integers = "unchecked"`: the operators are JavaScript's own, on the author's word that
    nothing overflows or divides by zero: `+`, `-`, `*` and `%` as they are and `/`
    truncated, on a number or a bigint as the type is held, and the bit operators and shifts
    of numbers to 32 bits (a `u32`'s read back as unsigned), those of wider numbers and of
    bigints through the runtime. Nothing wraps or checks, so it is exact wherever nothing
    overflows; `/` by zero is no panic. Any scope can set it.
  - `holding = "bigint"`: `isize` and `usize` are `bigint`s as the wider integers are, so
    every integer is exact, past 2^53 too. It decides how values are held, which every crate
    of the program shares, so it is set in `[translation]` alone. The runtime counts in
    numbers: a pointer-sized integer of a standard function's own signature crosses at each
    call, into a number and back, and one past 2^53 that reaches the runtime as a count or an
    index panics, `usize::MAX` aside, since no collection holds that many elements.
  - `holding = "number"`: every integer is a plain `number`, the 64 and 128 bit ones too,
    so a value past 2^53 is rounded; with `integers = "unchecked"`, the arithmetic of code
    that keeps below it. Like `bigint`, it is set in `[translation]` alone; `checked` and
    `wrapping` are computed by the runtime on the numbers. The runtime holds the wider
    integers as bigints, so one of a standard function's own signature crosses at each call,
    and an integer type's own methods, its parsing, formatting and hashing are exact up to
    2^53 and panic past it, each type's bounds aside.
- **Related:** 64 and 128 bit integers are `bigint`s under every holding but `number`. `f32` is `exact` (rounded through `Math.fround` after each
  operation and cast) or `f64`, for any scope: an `f32`'s arithmetic, casts and operator records
  are not rounded, so it holds the `f64` a number computes, and the runtime writes and computes
  with what it holds. Divergent wherever the rounding shows.
- **Default:** `checked` or `wrapping` according to the crate's `overflow-checks`
  setting, so debug builds panic and release builds wrap exactly as rustc's
  output does. Widths up to 32 bits are `number`; `isize` and `usize` are numbers
  while safe and canonical bigints otherwise; 64 and 128 bit integers are `bigint`;
  `f32` rounds through `Math.fround`, and a 64 or 128
  bit integer or a decimal read as one rounds once, deciding the rare `f64` that
  lands on a tie of two `f32`s by the exact value. Pointer-sized arithmetic stays
  exact across the safe-number boundary and overflows only past the type's own range.
- **Float functions:** `sin`, `exp`, `ln`, `powf`, `hypot`, `mul_add` and the
  rest are a port of Rust's own `libm`, for `f64` and `f32`, in each runtime. Native
  Rust takes them from the C library where the platform has one, whose last digit
  varies by platform and by processor, so the reference is the deterministic one:
  the math Rust brings where it brings its own, the pinned toolchain's `libm`
  (`tooling/oracles/libm`, copied by `pixi run generate:libm` and held to the toolchain's by
  a gate). Each port matches it bit for bit, and parity's native run computes with it
  too (`tooling/oracles/reference_math`, which the fixture probe links in place of the C
  library's). JavaScript's built-in `Math` functions and the platform's are not used:
  they differ from Rust's in the last digit on some inputs.

### 5.2 Option

- **Translation:** `T | null`, where a payload that may itself be `null`
  (`Option<Option<T>>`, `Option<()>`, a type parameter) is boxed in a runtime `Some`. Every
  combinator is lowered.

### 5.3 Result

- **Translation:** `{ ok: true, value: T } | { ok: false, error: E }`, with `?` lowered as an
  early return in every position, applying the `From` conversion of the error type.

### 5.4 Value semantics

- **Scope:** `Copy` and `Clone` types, assignment and argument passing of structs,
  `&mut` to scalars, `mem::swap` and `mem::take`, string mutation.
- **Translation:** `Copy` structs are copied on assignment and when passed by value,
  so later mutation cannot alias. `&mut` to a number, a string, an enum or an option is a
  `{ value }` cell; `&mut` to an object is the object, and assignment through it replaces its
  contents in place. A `&mut T` to a type
  parameter is whichever of the two its holder keeps: generic code cannot know,
  so it reads and writes such a reference through the runtime. A copy reaches as
  deep as Rust's: through tuples, arrays, structs, enum variants and the payloads
  of `Option` and `Result`, and through the record of the `Copy` bound for a type
  parameter. `mem::swap`, `mem::replace` and `mem::take` are exact.
- **Constants:** every use of a `const` is a value of its own, as in Rust, so
  changing one use never changes another. A constant nothing can change in place
  (a number, a string, a fieldless enum) is one shared value; a `Copy` object is
  copied at each use; an owned value such as a `Vec` is lowered to a function and
  evaluated at each use, including each element of `[CONSTANT; n]`. A `static` is
  one place. Every constant and static is a function declaration that gives its
  value, the others computing it on first use and keeping it, because a function
  declaration exists before any code of its module runs: Rust has no order of
  loading, and a module reached through a cycle of imports finds its constants
  whole. A trait record holds an associated constant as that function. A
  `static mut`, which rustc reaches through a raw pointer, is read and written in
  place: its function gives the cell that holds it, so every module shares it.
- **Drops:** values are dropped where Rust drops them. A temporary lives until
  the end of the scope rustc assigns it (the enclosing statement, a condition, a
  match arm), so a `RefCell` borrow taken in an `if` condition is released before
  the body runs; a value nobody takes is dropped where it was produced. Generic
  code drops a value of a type parameter with the drop function its caller hands
  it for that type, and a value of an associated type with the one the bound's
  record carries. A value of a type whose `Drop` impl has bounds keeps the records
  of them from where it is built, as a trait object keeps its vtable, so whatever
  drops it hands its destructor what the bounds give without knowing the type's
  arguments. The ADT type in the IR also carries its const arguments, and generated
  glue hands those to a const-generic destructor. A part moves out on its own and what is left is dropped where the
  whole would have been: a field of a struct, of `Reverse` or an end of a range,
  the payload of an option, a result or a ready `Poll`, what a box in a part
  holds, a part of a temporary, and an element of an array, whose remaining
  elements drop in the order Rust's drop elaboration gives them. Where the
  alternatives of an or-pattern move different parts, what moved is what the one
  that matched moved.
- **Closures:** a closure that takes a value, whole or a part of one, owns a
  value of its own from where it is made: a copy of a `Copy` value, or what was
  moved in. What it does to its value is not seen outside, nor what is done
  outside in it, and two closures made from one local each have their own. A
  part with a destructor is the closure's to drop, and the rest of its value
  stays with the owner, which drops only that. A closure that holds values a
  clone must copy, because it changes them or they are not `Copy`, is made by a
  function of them, and its clone calls that function again with their clones;
  any other closure's clone shares it.
- **Functions as values:** a function of the crate, or a method of one of its
  traits, is the function itself, the method of the impl its arguments select. A
  function of the standard library, or a method of one of its traits, is a
  closure that calls it with its parameters, the call resolved as any call to it
  is, so whatever cannot be called cannot be taken as a value either.

### 5.5 Equality and ordering

- **Translation:** a generated or runtime equality for types that derive `PartialEq`, and
  comparison for `PartialOrd`.
- **Default:** `structural`, through the `PartialEq`, `PartialOrd` and `Ord`
  records of each type. A record carries the methods a type overrides (`ne`, `lt`, `le`,
  `gt`, `ge`, `max`, `min`, `clamp`), and generic code and the standard library call them
  where Rust does, so a comparison with side effects runs as it does in Rust. `Rc`'s `==`
  compares by identity first when what it holds is `Eq`, as Rust specializes it. A generic
  `PartialEq` record carries whether `Eq` also holds, so this choice remains exact after
  monomorphization is erased.
  A debug record similarly carries whether an iterator has Rust's trusted random-access marker;
  generic `Zip` values therefore write either `Zip` alone or both iterators as Rust does.

### 5.6 Strings

- **Scope:** `len`, byte indexing and slicing, `chars`, comparisons.
- **Strategies:**
  - `utf8`: lengths and indices in UTF-8 bytes, `chars` by code point. Exact.
  - `utf16`: native JavaScript string semantics: every length and offset, of a search, a
    slice, a boundary or what a `String` is changed at, is in the UTF-16 code units a
    JavaScript string is made of, and a boundary inside a character of two units is none.
    Fast, and divergent for any non-ASCII text. The runtime is the program's, so `strings` is
    set in `[translation]` alone, and every module tells the runtime when it measures in
    units. `char::len_utf8`, `char::encode_utf8` and `as_bytes` stay in UTF-8.
- **Default:** `utf8`. Strings are JavaScript strings; lengths, indices and
  slicing are measured in UTF-8 bytes, slicing inside a character panics like
  Rust, and `chars` iterates code points.

### 5.7 Panics and bounds

- **Strategies:** `panics` is `throw` (a `RustPanic` error unwinds, running the
  destructors of every scope it leaves, as `panic = "unwind"` does), `abort` (the panic is
  reported as Rust's default hook reports it and ends the process where it is, as
  `panic = "abort"` does) or `immediate-abort` (it ends the process with nothing reported).
  The runtime is the program's, so `panics` is set in `[translation]` alone, and every module
  of the program tells the runtime when it aborts. Under either abort nothing unwinds: no
  destructor runs and the line waiting on standard output is lost with the process, and an
  island is compiled with the same strategy, its hook handing the host the panic that ends it.
  `bounds` is `checked` (indexing by a position, `unwrap` and `expect` check what they
  reach, as Rust's do) or `unchecked`, for any scope: the author promises that what each
  reaches is there, as `get_unchecked` and `unwrap_unchecked` take the author's word, and
  nothing is checked. An element of an array or a vector is then read and assigned as it is,
  with no reference object, and the message of an `expect` is still evaluated, since Rust
  evaluates it whether the value is there or not. Where the promise is broken the program is
  wrong, as Rust's is: a read past the end gives `undefined`. A range still checks, and so do
  the records generic code indexes through; checking a promise that holds changes nothing.
- **Default:** what the profile's `panic` says, so a crate built to abort aborts, and
  `checked`, with Rust's panic messages. A binary's
  entry module catches a panic that reaches `main`, prints it to standard error
  and exits with status 101; an `Err` returned from `main` prints as
  `Error: {err:?}` and exits with status 1. A destructor that panics while a panic unwinds
  aborts the process, as Rust's cleanup does; the destructors after one that panics on a
  normal exit still run. `std::process::exit` and `std::process::abort` run no destructor,
  in a browser too, where each ends the program by an exception that passes every cleanup
  by, and a trap in an island aborts the program, as Rust aborts by trapping there.

### 5.8 Structs, impls and enums

- **Translation:** a data type plus an object of functions taking `self`, never a class: what a
  type does is functions of a module, so a bundler keeps only those a program calls. Fieldless
  enums are string literal unions, others a union tagged by `tag`, a field of that name taking
  another. A TypeScript `enum` is not used: it is syntax a tool must compile rather than erase.
  `mem::discriminant` is the integer its enum's
  discriminants are, with that integer's records and a `Debug` that names it; of a type
  parameter or of a type that is no enum of the program's, it is an error.

### 5.9 Traits and generics

- **Translation:** each impl's methods live under the trait name (`Point.Display.fmt`), and
  generic code receives an implementation record for each bound. `dyn Trait` and `impl Trait`
  resolve to the trait's interface type. A generic function takes, after its operands, its
  const parameters, a dictionary for each bound, and one optional drop function
  for each type parameter whose values may need dropping. A generic impl's
  record is a factory taking the same for the impl, and a trait method takes
  them for the generics it declares itself. `impl Trait` is its hidden type.
  A pointer to a trait object is a fat pointer, `{ data, vtable }`, as in Rust:
  for `&dyn Trait` and `Box<dyn Trait>` the data is the concrete value, and for a
  trait object behind `Rc`, a cell, a lock or a guard it is those wrappers, so
  `Rc<RefCell<T>>` coerces to `Rc<RefCell<dyn Trait>>` and keeps sharing its
  allocation, and what a lock's method gives, inside a result or a lock's error, is paired
  with the vtable again. A struct of the crate whose last field is the trait object is such a
  wrapper: the struct is the data, its other fields are read out of it, and its
  last field is a pair of that field and the vtable. Its destructor receives the rebuilt
  unsized struct before that object's field is dropped. A generic function that
  holds a type parameter in a struct reads the struct as its own, so a trait
  object as that parameter is rejected; one that takes `&T` is handed the object,
  and a record of `T`'s bound that calls through the object's vtable. A trait
  object names its trait's associated types (`dyn Source<Item = u8>`), which its
  vtable's methods give; a method generic of its own is bound `Self: Sized`, as
  Rust asks of a trait with objects, and is no method of the object. An object of
  an iterator trait is the runtime's iterator of its items, behind a box or a
  reference; one of auto traits alone (`dyn Send`) is a pair whose vtable holds
  only drop glue. `dyn Any`'s vtable holds the identity of its value's type: the
  hash rustc's `TypeId` holds of the type, which `TypeId::of`, `is` and the
  downcasts compare, and which a bound by `Any` hands generic code, or, of a type
  built of its parameters, its callers hand it whole with its layout. Swift holds it
  as Rust's two words, so a `TypeId` hashes, orders and writes as Rust's; the
  TypeScript runtime holds it as text and refuses those. The vtable holds the trait's methods, each supertrait's record by
  name (which makes upcasting a spread), and the concrete type's drop glue. A
  standard type has the record of each trait it implements that a bound can ask
  for, `FromStr` among them, so `text.parse::<T>()` and `T::from_str` in generic
  code parse through the record of the bound. A bound by a trait nothing calls a
  method of (`Send`, `Sync`, `Unpin`, `Any`) hands nothing on, and a standard
  supertrait's record is handed beside its bound's (`Clone` beside `Copy`,
  `Borrow` beside `BorrowMut`, `Iterator` beside `DoubleEndedIterator`). A
  standard method generic over an iterator or an iterable (`Sum::sum`,
  `Extend::extend`) takes it, its record and its glue, as a trait method of the
  crate takes its own generics.
