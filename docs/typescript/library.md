# The standard library

## Collections

A `LinkedList` is nodes linked both ways, so its ends and `append` take no walk and `split_off`
walks from the nearer end; its iterators snapshot what they lend, it compares, hashes and clones as
Rust's does element by element front to back, and it drops front to back, going on where an
element's drop panics (`collections/linked-list/`).

## Paths, the environment and files

`OsStr`, `OsString`, `Path` and `PathBuf` are the array of their bytes, as a `Vec<u8>` is, so a
buffer grows by `RawVec`'s cap, `into_vec` keeps it, and a `&mut` of one is the array; text is
viewed as one by its UTF-8 (`path/`). A path is read by a port of Rust's `Components`, the two-ended
state machine of a Unix path, so its comparisons, its hash, `parent`, `file_name` and the rest are
Rust's; its `Debug` and `display` write as `Utf8Chunks::debug` and `ByteStr` do, call by call.
`Component` and `Prefix` are tagged objects, `Prefix`'s server variants holding two values.

`CStr` and `CString` are the array of their bytes, the nul last, a box or a shared pointer of one
the same array, and a `CString` a box whose room is its bytes, so `into_bytes` keeps that room and
`CString::new` of a borrow copies into room for the nul; a C string's `Debug` writes as `ByteStr`'s,
and its errors are classes, `FromBytesWithNulError` a tagged object (`ffi/`). A `CStr` indexed from
a position is a copy of its tail, panicking past its nul where it is indexed, as `Index::index`
tracks its caller, and `CStr::bytes` a class that points into the C string, whose `Debug` writes an
address of the object that stands for the C string's place, and the `c_char` its marker names.

`std::env` reads the host process under Deno and Node: its arguments past the runtime's own, its
environment in the host's order, and its working directory (`env/`). The environment is held as
Rust's process holds it, as bytes in its order. What the program sets is set on the host too, and
reads back as it was set. In a browser it is a Unix process with no arguments, an empty environment
and no filesystem. `current_dir`, `set_current_dir` and `current_exe` there give Rust's
`Unsupported` error. An `io::Error` of an operating system's code (`Os`) takes its kind and text
from a table of the platform's codes, written by `pixi run generate:errors` from Rust's own
`decode_error_kind` and `strerror_r` on that platform (`io/os-errors.ts`). `last_os_error` gives the
code the host's last failing call gave, as `errno` holds it: 0 until one fails.

`std::fs` calls Node's synchronous `fs`, which Deno gives too, each path handed as its text where
its bytes are UTF-8 and as a `Buffer` of them otherwise, and each failure the `io::Error` of its
`errno` (`fs/`). Deno names a directory's entries by text, so there an entry's name is the UTF-8 of
that text; in a browser every call gives Rust's `Unsupported` error. Node names no `lseek`, so a
`File` keeps its offset in the open description its clones share, as the kernel's is; `try_clone`
opens `/dev/fd/N`. `read_dir` reads `opendirSync`'s stream, in the order `readdir` gives. `copy`
copies from the descriptor it checked to one it made with the source's permissions, as Rust's
`io::copy` does. Where Rust's library makes a call Node does not name, it takes Rust's own path for
a system without that call: `rename_noreplace` links then unlinks. `remove_dir_all` walks the tree
through `/proc/self/fd` on Linux, by descriptor as Rust's `openat` does, and elsewhere checks the
root as Rust does and hands the tree to the host's recursive removal, which works by descriptor too.
A `File`'s locks are `flock`'s, which Deno takes on an `FsFile` it opens at `/dev/fd/N`: one per
open description, kept until its last `File` is dropped, so another open of the file, in this
process or another, sees them (`fs/locks.ts`, `fs/file-locks.ts`). Node has no `flock`, and there each
lock fails with the `Unsupported` error Rust's library gives on a system without one. A file's times
are as fine as the host gives them: nanoseconds in Node, and in Deno milliseconds, a change time
whole seconds. `SystemTime::now` is the host's clock, which is whole milliseconds.

`std::process` runs a child to its end with `status` and `output` (`process/spawn.ts`). A `Command` holds
what Rust's Unix `Command` holds: its arguments as C strings, each one holding a NUL replaced by
`<string-with-nul>` and noted so the spawn fails with `InvalidInput`, and its environment changes as
`CommandEnv` keeps them, sorted by their bytes, with whether it set or removed `PATH`. The child is
always handed the whole environment Rust would build for it, the program's own where the command
changed nothing, because the host's spawn merges what it is given into its own. Rust finds a bare
program on the parent's `PATH` through `posix_spawnp`, or on the child's once the command set or
removed `PATH`, through `execvp`, which falls back to `/usr/bin:/bin` on Darwin and `/bin:/usr/bin`
elsewhere. Neither host searches that way, so the runtime finds the program itself, as `execvp`
does, and hands the host its path: under Node always, with `argv0` keeping the name the program was
given, and under Deno only where the host's search would differ, where the child's `argv[0]` is
then the path found. Deno runs `Deno.Command` with `clearEnv`; Node runs `spawnSync`.

A wait status is the raw status Rust's `ExitStatus` holds, read by each system's macros (Darwin's
`WSTOPSIG` unmasked) and shown with the platform's own table of signal names; a host reports a
signal's name, which is mapped back to its number. Neither host reports a core dump, so a status
never has its core bit. `output`'s vectors grow as `read_to_end` grows one reading a pipe that holds
everything the child wrote. The hosts take arguments and environment values only as text, so one
that is not UTF-8 fails the spawn with `InvalidInput`. Under `status`, a stream the command pipes is
read by the host where Rust's child would block once the pipe filled. In a browser every call gives
Rust's `Unsupported` error.

`spawn` starts a child that runs beside the program (`process/child.ts`). The host moves a pipe's
bytes only as its event loop turns, which the program's thread never lets it, so the first child
starts a worker (`process/descriptors.ts`), the one an island's descriptors are kept in
(`island/system/`), which starts each child and holds the program's end of its pipes. The program
sends the worker a call and waits on it, as it would wait in the system's: a read waits for the
child to write, a write for room in a pipe of Linux's 64 KiB, and `wait` for the child to end. What
the worker has not handed a child when the process ends is handed over first, as the system keeps it
for the child (`island/system/pumps.ts`). `wait_with_output` reads both pipes as they come, each
vector grown as if its pipe held everything at once.

A stream made of something the program holds sends `status` and `output` the same way. Another
child's pipe is the worker's already. A file is handed to the child by its descriptor where the two
can share the offset, which a file keeps the kernel's equal to for as long as it is only read and
written (`fs/offsets.ts`): after a seek the kernel's is moved up to the program's by reading what is
between, and after the child ran Linux tells where it left it. Where the offset cannot be shared, a
seek back or a system that does not tell, the worker opens the file again and moves the bytes
itself, at an offset the program reads and sets through it. `File::try_clone` shares one descriptor,
as the hosts have no `dup`.

`std::os::fd`'s descriptors are all one `File` object (`fs/descriptors.ts`): an `OwnedFd`, a
`BorrowedFd`, an end of `io::pipe`, the program's end of a child's stream and a file are each made
of another as it is, and a `BorrowedFd` is the object it was borrowed of. Each is known by a number
of its own, one the system gives the null device, so `as_raw_fd` and `from_raw_fd` round-trip it,
and -1 is refused where `from_raw_fd` or `borrow_raw` was called. `CommandExt` sets `arg0`, `uid`,
`gid` and `setsid` through the worker's `spawn`, and `exec` runs the program as a child with this
process's streams and then ends as it did. What only a fork gives a child, a process group,
supplementary groups, a root directory or code run in it before its program, is refused at the
call: a JavaScript host starts a child by a call that sets none of them.

## Capacities and strings

A vector, a deque and a heap keep `RawVec`'s cap beside the array that holds their elements, grown
as Rust's grows it by the layout of the elements, which the call that makes one hands
(`vec/capacity.ts`): a push that fills it doubles it, `reserve`, `extend` and `collect` reserve as
their `Spec*` impls do, a vector's own `IntoIter` collected back keeps its buffer, and an
`InPlaceIterable` adapter of one is collected in it where the layouts allow. Room asked for is
granted, as an allocation that succeeds, and refused with Rust's capacity overflow where the layout
cannot hold it, the count taken as the program holds a `usize`. A vector made where nothing handed
its layout keeps no cap, and reading it is an error.

A `String` is a JS string, as a `&str` is, except in a program that reads a string's capacity
(`String::capacity`, or a vector's capacity where a string hands a vector its buffer) or the address
of text, itself or through generic code that is handed `str`: the build
decides that once for every crate of the program (`rydshift_ir::capacity`,
`Program::string_capacity`), and such a program holds each `String` as the runtime's `RustString`
(`string/`), its text, its length and its cap, which every operation grows, keeps or makes as Rust's
does (`StringHolding`, `calls/string_objects.rs`). The checked UTF-8 constructors validate with the
runtime's Rust validator; their unsafe unchecked forms decode the caller-guaranteed valid bytes
directly and an owned one preserves its vector's capacity. What reads a string as text reads its
`text`; `format!` and `to_string` write it write by write through the formatter, `to_string`
specialized by the type as the standard library specializes it (`Display`'s `specToString`), so such
a program's formatting is never one template literal. An uninitialized boxed value has the opaque
`unknown` type until `Box::write` supplies its real value, so an object-held `String` is not
confused with the temporary empty allocation marker.

A `Cow`, of `str` as of anything else, is tagged with its variant (`borrow/cow.ts`). What it owns is
read as what it borrows through the record of `ToOwned`, whose `borrow` is the owned value itself
except for a `String` held as an object, which borrows as its text; a `Cow` of `str` compares with
text of another type by the text of each (`PartialEqText`), and conversion to a boxed `str` moves
that same text from either variant. `Option::as_deref` maps a cell or lock guard to its `v`, while
an `Arc` maps to the value its shared runtime pointer holds.

## Slices

A mutable slice is a view of its source; a mutable reference to that reference is a `Ref` place, not
the slice view itself. `chunks_mut` and `chunks_exact_mut` return disjoint views that write through
it, with the exact form omitting the trailing short window. A shared reborrow of a mutable slice and
an unsized slice used as a generic argument preserve that view representation. A `&mut [T; N]` that
part of a slice lends is an array whose element reads and writes reach the slice
(`vec/array-view.ts`'s `arrayProxy`). This covers `first_chunk_mut` and its kin, `as_mut_array` and
`TryFrom<&mut [T]>`. A `&mut [T; N]` of a whole array is that array itself. `as_chunks_mut` lends a
slice of such arrays, and writing an array into it writes its elements. `as_flattened_mut` lends the
arrays' elements through the same view (`vec/array-chunks.ts`). `TryFrom<Rc<[T]>>` of `Rc<[T; N]>`
hands back the same `Rc`. A `&mut` of a shared reference, of a mutable one to a slice or an array,
of a mutable one to an object, or of a function is a reference object (`boxed_mutable_reference`): writing through it makes the
reference view another place, and leaves what it viewed as it was. Calling the function reads it
from that reference. Indices handed to slice, text and collection runtime operations keep the
program's exact hybrid or bigint `usize`; the operation checks the exact value before converting a
valid array position to a JavaScript number.

## Formatting and errors

A float, and an integer in exponent notation with zeros of precision, is written in the parts Rust's
`flt2dec` and `exp_u64` render, each by its own `write_str` and its padding by `write_char`, as a
writer of the crate's sees Rust's (`fmt/numfmt.ts`, `num/float/parts.ts`). `f32::classify` and
`f64::classify` return the name of Rust's `FpCategory` variant, including the subnormal category,
and patterns compare that name. An `ErrorKind` is its variant's name too, ordered and hashed by the
discriminant its place in Rust's declaration gives it. An `io::Error` is either its `ErrorKind` or a
kind beside the owned
`dyn Error` handed to `new` or `other` (`io/error.ts`). Its formatting, inner access and
`Error::source` dispatch through that object's vtable, and conversion from `ErrorKind` is the
kind-only form. Checked conversions from `char` to `u8` or `u16` return the runtime's distinct
`TryFromCharError`; checked `u32` to `char` conversions return `CharTryFromError`.

## `proc_macro`

A translated program is never a procedural macro, so `proc_macro`'s bridge is never connected
(`proc-macro/`). A `TokenStream` is only ever the empty one: `new` and `Default` make it, its
`Display` writes nothing and its `Debug` `TokenStream []`, `is_empty` is true, `into_iter` gives no
tree and `expand_expr` the `ExpandError`. `FromIterator` and `Extend` of trees or streams ask the
iterator's hint at the helper's own site, refuse a lower bound no buffer of 20-byte trees or 4-byte
stream handles holds, and step it. `Delimiter` and `Spacing` are their variants' names. A span or a
token is only made by a constructor that asks the bridge, so the driver turns a call handed one into
its earlier operands and no value; the constructors themselves panic as the bridge's absence makes
them, after `Punct::new` refuses a character no punctuation and a float literal one not finite.

## Conversions

A standard `From` that clones what a slice or an array borrows makes a vector, a boxed slice or a
shared slice of each element's clone by the `Clone` record its impl's proof nests, as `to_vec`,
`clone_from_ref` and `from_iter_exact` call it, each at its own location; a shared pointer of text
or elements takes what owns them, a tuple and an array of its parts are one array, and a borrow of
an option is its `as_ref` or `as_mut` (`expressions/conversions.rs`).

## Input, output and addresses

A handle of standard output or standard error, and its lock, are `undefined`: what makes one is
still evaluated. Every `io::Write` method on them, and `print!`, is their record's: standard
output's is a `LineWriter` of a kibibyte over the raw stream, made at its first write, so a write
counts and holds back what Rust's does and an abort loses what it buffers; standard error's is the
raw stream; `write_fmt` writes each piece by `write_all`, failing where the standard library's own
instance does (`io/streams.ts`, the raw streams in `io/io.ts`). The runtime counts the bytes a
reader or a writer gives exactly (`io/count.ts`): a number while safe, and a bigint past 2^53, which
only a crate's impl can give. An adapter hands such a count back as it was given, adds counts
wrapping as the standard library does, and prints a count past its buffer exactly in its panic.

Any other writer goes through an `IoWriteRecord`: a crate's impl, whose record fills in Rust's
`write_all` (by `write`, `WriteZero` where a write takes nothing) and `write_fmt` (each piece by
`write_all`, a panic where a formatter fails while the writer did not); the runtime's for a
`Vec<u8>`, a `VecDeque<u8>`, a `&mut [u8]` (which each write leaves to what it did not fill) and the
streams, handed to generic code with their counts made bigints by `wideWrites` or numbers by
`numberWrites` where a program holds `usize` so, and called directly with the count converted where
the call crosses; a box's and a `&mut`'s, those of what they hold; and a `dyn Write`'s, through its
vtable (`io/write.ts`). A `BufReader` keeps one buffer for its life and whether a read has
initialized it, and reads through the records of what it wraps, as `Take` does; every reader's
`readBuf` is told whether the buffer it reads into is initialized and leaves that as Rust's
`read_buf` leaves its cursor; a `BorrowedBuf` and its `BorrowedCursor` are ports of Rust's
(`io/borrowed-buf.ts`), filled from the start of the slice they lend, its initialized part counted
apart, so `read_buf_exact` and an `append` past the cursor's room behave as Rust's do, which
`read_to_end`, a `BufReader`'s fill and `io::copy` read by; a `BufWriter` and a `LineWriter` are
made with the record of the writer they wrap, which their writes and their drop reach it by, so the
drop flushes through it unless that writer panicked (`io/buffered/`).

An address is the runtime's: a version-four one the number of its bits, a version-six one a bigint,
an `IpAddr` and a `SocketAddr` tagged with their variant, and a socket address an object its setters
replace whole through the `Ref` that borrows it, so a copy of one is itself; each parses as
`core::net`'s parser reads and hashes the bytes Rust's `Hash` writes on a little-endian target, and
an `Ipv6MulticastScope` is its discriminant, compared and hashed by it as its derived traits are
(`net/`).

The standard `io::Write` implementations whose writer types are generated use fixed runtime records;
crate implementations and generic bounds use their generated or handed records.

## Integers

Integer literals follow the same holding decision: fixed wide integers are bigint literals,
pointer-sized exact integers choose a number or bigint by magnitude, and every narrower literal is
within JavaScript's exact integer range. Pointer-sized values returned by the number-counted runtime
use that same hybrid representation; the runtime's `2^64` sentinel for `usize::MAX` becomes the
exact bigint value at the boundary. An exact-mode `enumerate` is typed as the `MapIter` that crosses
its number-held runtime index into the program's hybrid `usize`, and its clone record composes the
concrete enumerator clone with the crossing mapper.

## Atomics and uninitialized values

An `Atomic<T>` is an `AtomicCell<T>` whose concrete construction stores the integer namespace that
implements its wrapping and bitwise operations. The cell itself does not constrain `T` in
TypeScript, so a Rust `AtomicPrimitive` type parameter or associated type can occur in generic
functions and data types; rustc has already enforced that bound. The bigint namespaces give
`AtomicI128` and `AtomicU128` the same operations as every narrower integer atomic. `MaybeUninit`,
`Box::new_uninit` and `Box::write` erase to the value they initialize. Their IR still records the
wrapper, so dropping a `MaybeUninit<T>` never invokes the drop of `T`. `Box::leak` gives the `&mut`
of what the box held: an object is its own, and a value borrowed through a `Ref` is held in a fresh
`cell`.
