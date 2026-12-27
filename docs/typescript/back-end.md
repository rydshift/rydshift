# What the back end generates

## The plugin

The TypeScript back end, and its plugin, `rydshift-typescript` (`main.rs`). The only code that
touches oxc or knows what `@rydshift/mirror` exports (`runtime/`). `island/wasm.rs` reads what a
built WebAssembly island declares, and `island/check.rs` checks it. `calls/` generates std calls by
family, `drops/` drop glue and live flags, `js/` the oxc AST builders, `host/` the platform's
operations and the conversions around them (`callback.rs`: a closure the platform calls).
`conformance/` answers the conformance runner (`rydshift-typescript conformance <command>`): how its
output is laid out and named, which strategies a suite is built with again, the runtime's build, the
type-check, a run of an entry under Deno through `conformance/driver.ts`, and whether a build with
islands generated the same files.

## Temporaries and drops

Temporary holders are attached to rustc's temporary scopes, block remainders, or the body that owns
an otherwise outermost holder. Their generated `try`/`finally` blocks drop in reverse construction
order. An earlier call operand that must wait while a later operand constructs a longer-lived
temporary is dropped first if that later operand unwinds, before the temporary's own scope drops it.
Standard-library operations that can discard an owned value are handed its generated glue; a
replacement holds the new value once the old value's destructor has run, or panicked.

A closure that owns a value with a destructor, handed by value to a standard function that keeps no
hold of it (it is in neither the output nor another argument, nor handed to a thread or the panic
hook), is dropped once the call returns or as it panics (`format/released.rs`); a function that
calls it once by value drops it as that call ends in the runtime, as `cmp::max_by` and
`Ordering::then_with` do.

## Records

The standard `Deref` and `DerefMut` records for a mutable reference preserve its reference object
when the pointee is value-like: `Deref` reads it, while `DerefMut` lends it. For an object pointee,
both use the object directly (`calls/places.rs`). A callable type parameter is value-like here:
`&mut F` remains a reference object so assigning through it replaces the callable in its Rust place,
and calling through it reads the current callable from that object, each borrow of a borrow in turn
(`borrowed_function`, `expressions/program_callables/borrows.rs`).

Standard `Index` and `IndexMut` records similarly preserve mutable range views for sequences and
UTF-8 text, including writes through a generic `&mut str` range and in-place ASCII case conversion.
A `String` held as an object lends that range through a text reference which replaces the object's
fields in place. Map records carry the selected borrowed-key hashing, equality, and ordering
records.

A `SliceIndex` record, built where the index's type is known, has `get`, `getMut`, `index` and
`indexMut` members, each of which makes the call that index would make if written out. Generic code
indexes a slice, a vector or text by a type parameter through that record: `get` and `get_mut`,
`Index` and `IndexMut`, and the `Index` records it hands on (`calls/records/slice_index.rs`). When
string capacities are observable, a tree range borrowed as `str` converts both bounds to the stored
`RustString` form and compares them with the stored key's records.

`Option::as_deref` dispatches custom and generic payloads through their selected `Deref` record.
Standard erased wrappers, including `Pin` and `ManuallyDrop`, keep the represented value, while a
non-text `Cow` maps its present variant through `Cow.deref`; an `Rc` or an `Arc` maps to the value
it shares, and an option of a reference to a pointer to that pointer.

A call of a function of the crate writes out its type arguments, those of the associated types the
callee declares a type parameter for among them, each as the call's argument and result types show
it (`expressions/calls/type_arguments.rs`); a call that cannot show one leaves them all to
inference. An impl's record resolves what the impls of its trait's bounds fix their associated types
at from their proofs, and the standard records of `Deref`, `Index` and `BuildHasherDefault` carry
the glue of the associated type they fix. A record's member of a bound of an associated type generic
over parameters of its own, that declares bounds of them or takes constants, is a function of those
constants and of their records, which a use hands from its proof (`calls/records/own.rs`); so is its
member of the type's glue. Slice joining and concatenation similarly
dispatch generic parts through their selected `Borrow<str>` or `Borrow<[T]>` record before calling
the text or vector runtime operation. `AsRef<[T]>` of a vector's `IntoIter` and `Drain` and of a
slice's `Iter` and `IterMut`, each an `ArrayIter`, is the elements it has left (`iter/viewed.ts`).
The impl of every type by its `Into`, `TryFrom` and the `TryInto` that stands on it, is `Ok` of that
`into`, as a record and as a direct call of a value no cast converts
(`calls/records/conversions.rs`). Joining slices distinguishes a single-element separator from a
slice separator, whose elements are cloned into the result in order. `ControlFlow` uses the runtime
`Result` shape, with `Continue` as success and `Break` as failure, including its variant-specific
drop behavior and `?` branching.

Borrowed hash and tree set operators dispatch through their standard trait records and return owned
sets, matching the corresponding lazy set operation followed by cloning and collection.

The records of `Pin` clone and format its pointer, while comparison and hashing use that pointer's
selected `Deref` record, and its default is the pointer's. Array default records carry the fixed
length and drop partially made values if an element's default throws; `[T; 0]` and a box of a `str`
or a slice, whose impls ask no default of what they hold, are empty. A mutable slice or string
likewise defaults to its empty view. Slice iterators, mutable slice iterators, vector owning
iterators and `Empty` use one record that makes an empty `ArrayIter`.

A record of `Extend` hands the collection the iterator its bound makes; `()`'s takes each item by a
`for_each` and keeps none. Its `extendReserve` is the collection's own where Rust's writes one (a
vector's, a deque's and a heap's `reserve`, the hash tables' half of it once they hold entries, a
string's of characters), and the runtime's `extendOne` and `extendReserve` (`iter/extended.ts`) call
the record's or Rust's defaults: `extend` of the one item, and nothing. A call of either, on any
type, is a call of its impl's record. Text records accept boxed and borrowed-or-owned text, and
extend the string's place as it grows; tuple records are Rust's `default_extend`: each field
reserves for the hint, then a `for_each` hands each field its part by its `extend_one`, a panic
dropping the parts after it. An `extend` of a standard collection by references to what it holds
wraps the iterator in the adapter Rust's impl steps it through (`referenced_items`), cloning by the
`Clone` the driver nests in the impl's proof. Formatting arguments and panic locations expose their
standard copy, clone and formatting records. A waker is Rust's (`future/waker.ts`): data and a
table of four functions, which the program writes (`RawWaker::new`), or the runtime makes of what
an `Arc` shares and its `Wake`, of a closure or of a function pointer. A table in a static is an
object of its own and a constant's is shared by every one of the same functions, so `will_wake`
and `ptr::eq` answer as Rust's do; a waker's `Debug` writes the addresses of its data and table as
`fmt::Pointer` does (`fmt/pointer.ts`, `lang/address.ts`). A `LocalWaker` is a waker, as it is a
waker's `RawWaker` in Rust: generated code calls the waker's functions and reaches its own `Debug`
through the `LocalWaker` namespace, and an `Rc`'s `LocalWake` makes one as an `Arc`'s `Wake` makes a
waker. A context holds its local waker and the `&mut dyn Any` a `ContextBuilder` built it with
(`future/context-builder.ts`); `Context.ext` gives that, or the `()` the driver hands the call
where the context holds none, made an object as the program's coercion would make it.

## Places

Generated drop glue for an ADT reads stored generic layouts and bound records through distinct
symbols. It takes const arguments as values alongside the value being dropped and hands them to the
`Drop` impl, in the order the impl lists them, before bound records and type-parameter glue, so
`Buffer<3>` and `Buffer<64>` share a glue function and run their destructor with distinct constants.
A constant a value inside the type is at of the code that drops it, as the `N` of
`Option<Buffer<N>>`, is one more parameter of the glue, which is written beside the items
(`drops/glue/constants.rs`).

`Pin<Box<T>>` is held as the boxed value. Its mutable projection is emitted as a reference with a
getter and setter for a value-like pointee, so assigning through `Pin::as_mut` writes the original
local; an object pointee, including a trait object, is projected directly in place. An escaping
mutable reference is either a `Ref<T>` place or an object kept in place. Generic `mem::replace` and
`mem::swap` distinguish those at runtime; object replacement transfers own property descriptors to a
fresh old value and installs the replacement's descriptors on the stable object, so erased
iterators, futures, formatters, builders, guards and task objects need no type-specific downcast. An
object returned through a generic mutable reference remains that object when handed to these
operations, including an object such as `PeekMut` that also acts as a reference to what it guards.
An associated type fixed to a slice is resolved before that representation choice, so its mutable
reference is an array-or-slice view instead of a reference to an owned array.

Generic code borrows a place of its type parameter as a `Ref`, where code that names the type holds
a `&mut` of an object as the object. Neither form can be told from the value's type alone, so a
value that may hold a reference generic code made is turned where it enters code that names the
type (`expressions/program_callables/references.rs`): what a generic function, a trait's method, a
closure or a future gives; a field declared of a type parameter, as it is read or matched; an
argument of a callable any code may call; what an impl's method takes through its record; and the
items of an iterator stepped through a record (`Iter.turnedRecord`). `derefPlace` opens the
`Ref`, and leaves a guard, an object of its own. What holds references is turned in place, and
what is lent to generic code turned is turned back as the call ends. Whether a type can hold one is
asked of the type once (`holds.rs`), so a program whose generic code gives no mutable reference
writes nothing for it.

A box, a `MaybeUninit`, a `ManuallyDrop` and an `UnsafeCell` are the value they hold, so a `&mut` of
one of a type parameter is the same `T | Ref<T>` as a `&mut T`, read by `deref` and written by
`assignThrough` (`types/lending.rs`). A `&mut` of a boxed trait object is the object, and a `&mut` of
a reference to one is a `Ref` of the place that holds the reference.

An `if` whose condition is a boolean literal, as `cfg!` makes one, is written as the branch it takes:
TypeScript narrows nothing in code it knows is never reached, and would refuse the other branch.

## Raw pointers

`Rc::into_raw` and `Arc::into_raw` leave the count as it is, and the runtime keeps which allocation
the pointer was given of, by what the pointer keeps: the object, or the allocation its place lies in.
`from_raw` makes the reference again from that, and the reference drops as any other does.

A raw pointer of either mutability is what a `&mut` of what it points at is, or `null`: for a
value TypeScript holds by value, the `Ref<T>` of its place, and for an object, the object.
`&raw` and the coercion of a reference become a `ReferencePointer` coercion of the borrow, which
makes the `Ref` of the place borrowed, so a write to it later is read through the pointer, as in
Rust; one made of a shared reference that borrows no place here, or of a local Rust never writes,
is `Ptr.fixed` of the value, as a write to that place would leave the pointer dangling. A
dereference is a `PointerReference` coercion, which reads the `Ref` where a `&` is the value
(`expressions/pointers.rs`). Where the function assigns a place a pointer is made of, or one that
holds it, the object in the place stays and takes what is assigned (`Mem.overwrite`), with the
objects of the parts pointed at, and what moves out of the place is of objects of its own
(`Mem.relocated`), so the pointer reads what the place holds now (`expressions/places/storage.rs`,
from the `Storage` the IR keeps of the variable). An address is the runtime's
`Ptr.address`: an object's, given once from a counter and kept in a `WeakMap`, or 0 for null. A
value an island keeps is its handle, a `Placed`, whose address is the island's, so two handles of
the same value are the same pointer; a wide one is compared, ordered and hashed by the metadata it
carries after the address, as Rust's wide pointers are. A pointer to a trait object has its data's
address, and is compared and hashed by its vtable too.
A pointer to a value held by value, and a trait object made of a reference to one, has the address
of where its place lies, a `PlaceAddress` its `PlacedRef` or the object's `place` keeps: each
variable of the body a pointer or an object is made of a place of has storage the runtime reserves
at the size rustc gives it (`Ptr.storage`), declared where the function begins, and a part of one
lies at the offset rustc lays it out at, which the driver gives with the coercion (`PlaceWithin`).
A reference local the function binds once keeps the place it was made of, and a pointer read
through keeps its own (`expressions/place_addresses.rs`, with what the places are in
`rydshift_ir::places`). A pointer or an object made of a place none of those name is refused only
where the crate reads the address of a pointer to what it points at, or to a type parameter. An
object made of a reference to a value held by value, or of a borrow of a part of what one refers
to, addresses what holds that value, so that the next generation's reference keeps its place
(`expressions/placed_borrows.rs`).
A shared reference to a value held by value is a copy of it, except where the crate reads the
address of a pointer to its type: the crate is generated again with that type addressed
(`rydshift_ir::places::Addressed`, `crate_generation.rs`), and a shared reference to it is the
`Ref` of the place it was made of wherever its type is written, as a `&mut` of a value held by
value is: a local, a field, an element, an item, a callable's parameter and result. It is read
through where its value is read, and records of `&T` read through it (`RefRecord.placed*`). One
made of a raw pointer, `&*pointer`, is the `Ref` the pointer is. A
function of a module or of a type's own impl takes and gives it so, as the crate that generated
it keeps them, and so does a trait's method where the trait declares it of a type parameter;
another trait's method, and a function of a published translation another crate reaches, takes and
gives the value, which a local holding it keeps. As a value, a function is adapted to callers that
hand either (`Ptr.adapted`), and a closure takes either (`Ptr.kept`). What a getter of a slice, a
vector, a map, a set, a deque, a heap or a linked list gives is the `Ref` of where the element lies,
by the layout of the elements the driver gives at the call (`rydshift_ir::body::ElementLayout`,
`calls/placed_getters.rs`), and so is `&v[i]` of a vector or a slice. What an option's `as_ref`, the
guard of a `RefCell`, a `Mutex` or an `RwLock` or a map's entry lends lies in what holds it, at the
offset the driver gives at the call the same way (`calls/placed_lends.rs`): a borrow lays out its
cell, whose guards and their maps say where they lend from (`cell/cell-places.ts`), and an entry's
method its entry. What a bound by `Index`, `Deref`, `AsRef` or `Borrow` lends generic
code lies where the impl's record says, by a member beside the one that gives the value (`indexLent`,
`derefLent`, `asRefLent`, `borrowLent`; `calls/records/lent.rs`, `ptr/lent.ts`): a program's impl
gives what its method does, and the standard library's by how the collection's elements lie, which
the driver puts on the impl's proof (`ProofNode::elements`). A record without one throws where the
address is read. What a pattern binds by reference lies at its offset in what is matched, or at its
index in the slice (`rydshift_ir::body::BoundPart`, `patterns/bound.rs`), and behind a reference that
is itself a part of what is matched, in what that reference refers to. A copy of an item the
standard library lends a closure or a function of the program's made a value, as a copying iterator
lends its adapters' and an option's `filter` lends its own, lies in storage of its own of the size
rustc gives what the parameter refers to, or, of a generic type, the size the item is handed; a type
parameter's object lies in itself (`Body::param_referents` and `value_referents`, `Ptr.lentCopy`,
`lentGenericCopy` and `lentCopies`, `expressions/closures/copied.rs`), as Rust's lies in a slot of
the adapter's. A closure of a generic parameter is handed that size only where its body may read
the parameter's place (`rydshift_ir::places::reads_place_of`). A reference that keeps no place is
followed through the locals it reaches and refused where the address of its place is read
(`rydshift_ir::places::KeptReferences`); one that cannot be followed, as what generic code gives
nested in what it gives, is refused where it is made.
A slice and a box of one keep their elements in one array, whose first lies at the array's
`elementsAddress`, a part of one cut out as an array laid where its elements lie in the whole
(`lang/address.ts`), so a pointer to one is the address of its first element, by the layout of the elements its proof hands, beside its
length; the `Debug` of `chunks_mut` and its kin writes it. A box is written by `{:p}` as the object
it holds; a box of a value held by value whose address the crate reads is a cell (`BoxCell`,
`Ptr.boxedCell`), which `{:p}` writes the address of. Code that takes, gives or opens a box holds it
as whatever made it does: the types the crate boxes are grouped by the instances its calls and
proofs name (`rydshift_ir::places::BoxedAlike`), a box of a type parameter with the boxes of the
types it is instanced at, and where one of a group needs a cell and one is of a value held by value,
every box of it is one (`Addressed::cells`). An object in a cell is taken out where its type is
named, and lies where the box does (`Ptr.boxObject`). A box of an unsized value is never a cell, so
generic code whose parameter may stand for one (`GenericParam::may_be_unsized`) asks which it has. A box another crate may take, give or let go
of, one a reachable signature or a type's field names, is a cell whether or not its address is read,
as crates are generated before those that link them. A cell crosses to an island as what it holds
(`island/boxed.ts`).
An `Rc` is written as where its value lies. A
pointer to a trait object is written with its vtable's address, as Rust's `DynMetadata` is; an `AtomicPtr` holds the pointer as a pointer does, and its `fetch_*` reach memory and are set
aside.

In a crate that reads the address of text, a `&str` is the `Ref` of where its first byte lies: in
its string's buffer (`string/buffer.ts`), in storage a literal is given once, or past the start of
the text it was cut from by the bytes before it. What the standard library cuts out of text, its
ranges, trims, strips, splits and each piece of a search, is placed so (`calls/string/placed_text.rs`,
`str/placed.ts`, `str/placed-pieces.ts`). Text written by `encode_utf8` lies where the bytes it
wrote do, and text `from_utf8`, `from_utf8_unchecked`, `from_utf8_lossy` and `utf8_chunks` make of
bytes where those do, for which the crate reads the address of `[u8]`, so its shared byte slices
are views; `chars` and `char_indices` keep where their text lies, and the `as_str` of each gives
the rest there, a clone of the characters too (`calls/string/placed_made.rs`, `str/placed-made.ts`,
`iter/character-places.ts`). A path, an `OsStr` or a `CStr` is still a copy of the bytes it
views, but in such a crate each view is laid out where those bytes lie: `Path::new` and
`OsStr::new` of text, `from_bytes` and `from_bytes_with_nul` of a byte slice, and `parent`,
`file_name`, `file_stem`, `extension`, `strip_prefix`, `split_at`, each component and ancestor of
another view. So the text `to_str` and `to_string_lossy` give of one lies where Rust's does
(`calls/string/placed_views.rs`, `path/placed-os-str.ts`, `path/placed-paths.ts`,
`ffi/placed-c-str.ts`). A crate that reads no text address keeps the plain copies.

The elements of a vector, a deque or a heap that another takes lie where they did: `moveElements`
(`lang/address.ts`) hands on where they lie as two change places, one replaces another, one is
converted to another, and `into_iter`'s are collected in the buffer they came out of.

An owned conversion that Rust makes by handing a buffer on keeps where it lies, in a crate that
reads the address of text, of a byte or of a slice of bytes: `into_bytes`, `Vec::from` and the
`OsString` and `PathBuf` of a string lay the bytes where its text was, and `from_utf8`,
`from_utf8_unchecked`, `into_string` of operating-system text and of a C string give the string a
buffer placed where the bytes were. A C string's `into_bytes`, `into_bytes_with_nul`,
`from_vec_with_nul` and the C string `into_string` gives back in its error lie where its bytes did
(`calls/string/kept_buffers.rs`, `string/kept-buffers.ts`). Such a crate holds its strings as
objects (`rydshift_ir::capacity`). What gives back the same array needs nothing: the error of
`from_utf8`, that of `OsString::into_string`, `into_os_string`, and boxing a path, operating-system
text or a C string and unboxing it.

A `Box<str>` in a crate that places text is a cell of its text, a celled box as one of a value held
by value is, typed `Ref<string>`, and lies in a buffer of exactly its bytes, or dangles at 1 when
empty (`calls/string/boxed_text.rs`, `str/boxed-text.ts`). `into_boxed_str` and the `Box<str>`
collected from text lie where the string's buffer did when it had no spare room, and move as a
shrink does when it had; `<str>::into_string` and `String::from` lay the string's buffer where the
box was; one made of borrowed text, `Default` and a clone get a buffer of their own. `&*boxed`,
`deref`, `as_deref` and `Box::leak` lend the cell, so `as_ptr` reads where the box lies. Its other
records are its text's through the cell, and it crosses to an island as its text. A crate that
reads no text address holds a `Box<str>` as its text.

A dereference the IR checks is `Ptr.referenced`, `Ptr.dereferenced` or, handed the pointee's
layout, `Ptr.dereferencedSized`, each aborting on null through `panicNounwind` with Rust's
message; one it does not check is the pointer asserted non-null, which costs nothing. A pointer
erased to `*const ()` is typed `unknown`, the object it was made of, and a cast back asserts the
pointer type. A pointer to a trait object, a slice or text cast to one to a struct that ends in it
(`CoercionKind::Wrapping`) is the struct made around what it points at, its other fields the
zero-sized values the driver hands and each level keeping its destructor, and null stays null
(`expressions/wrapping.rs`). It lies where the object's data does (`Ptr.wrapping`), where the
slice's first element does (`Ptr.wrappingSlice`), or where the text does, its field reading and
writing the text's `Ref` (`Ptr.wrappingText`); a slice field is the slice itself, so a write
through the struct reaches the elements it was made of. The pointer records are functions of the pointer type, `Ptr.ThinHash<T>()`, so what
they are handed is typed by it.

## Patterns and callables

Web bindings represent a Rust `char` as a JavaScript string and validate that a platform result
contains exactly one Unicode scalar. `std::hint::spin_loop` emits no JavaScript operation, matching
the hint's lack of semantic effect while leaving scheduling to the JavaScript host. Patterns of
tagged standard enums, including both variants of `TryLockError`, compare the runtime object's `tag`
and read its numeric payload where the variant holds one. A mutable reference to a function value
uses the runtime reference object, so replacing a function pointer writes the caller's place.
Function-pointer comparisons and `ptr::fn_addr_eq` compare the stable synthetic addresses used by
pointer-to-integer casts, and so do the records generic code and the collections are handed for one
(`Ptr.ThinPartialEq`, `ThinOrd`, `ThinHash` and `ThinPointer`).
Shared function references remain the function value itself. When a callable reference is handed
through another callable bound, the call reads the referenced function and instantiates the
receiving bound with that function's signature, while keeping the original place borrowed rather
than transferring its drop glue.

Pattern bindings whose declared type is a mutable reference keep a writable reference to the matched
place, including whole `ref mut` bindings represented by a shared pattern read. Callable types
accept the optional caller locations that calls through `Fn` traits may append; closures without
`#[track_caller]` ignore them as JavaScript ignores extra arguments.
