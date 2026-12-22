# Errors

An `io::Error` crosses as the form it holds (`wire/io.rs`): the operating system's number, a
kind, a kind and the library's message, a kind and text the program made, a kind and the handle
of a payload of the program's, or a kind and the address of a payload the island keeps, which
the island follows with the payload's size and alignment as it gives one back, so `size_of_val`
and `align_of_val` read them. A kind crosses as its name. A payload stays on the side that made
it and drops there as its owner drops it. The island holds one of the program's by its handle
(`HostError`), and formats it, asks for its source and lets go of it through the host's functions
(`wire/error.rs`): the module `rydshift`'s imports in a WebAssembly island, the C functions
`rydshift_error_*` the Swift runtime exports to a native one. Letting go says whether the island
owned it, as one it was lent stays the program's. A cell the program lends while it borrows it is
lent as it is, and once the program's last borrow ends with the cell still lent the island's copy
owns what it holds: the handles of the program's payloads it holds are its own from then on, and a
copy of one, or the bits of one the island keeps, is no longer a copy (`cells/adopted.rs`). The
program hands such a cell over without lending its payloads again. The program holds one the island keeps by its
address, and formats it, asks for its source and drops it through the support's exports
(`shim/entries.rs`). Handed back to the island that keeps it, by value, it is that island's again;
another crate's island keeps it in a slot of its own crate's type, so to this one it is the
program's, as any.

A payload of a type of the crate's crosses as its value, so either side tells it apart by its
type, `is` and `downcast` among it. Classification walks, wherever an `io::Error` crosses, each
struct and enum of the crate that is not generic and implements `Error`, `Send` and `Sync`, but an
island value's, which stands for a value of the island's of its own type, as a
record that crosses both ways (`crossing/payloads.rs`, `Classification::payloads`), and the island
reads, gives back and lets go of each through functions written beside its codec and exported by
names rustc's identity of the type makes, which the crate's root table declares
(`shim/payloads.rs`, `__rydshift_payloads`, `wire/payload.rs`). The program writes such a payload
as a kind, its handle, the identity and its value's bytes after their length: an island that
holds the type reads the value and lets go of the handle, given or lent, and one that does not
holds the handle as any. The island gives one back as a kind, the identity and the value only
where the program holds the type, which it asks through the host's `payload_known`, and keeps it
by its address otherwise. The program registers how to make the error object of each such type
before it calls its island, so an error the island made of one is given back as its value even
where the program boxes none itself: the driver proves `From<T> for Box<dyn Error + Send + Sync>`
of each, which carries the impl of `Error` and the layout the object keeps
(`resolve/island_payloads.rs`, `Crate::island_payloads`). The TypeScript back end registers the
copy of the object a worker's message would carry in the module that declares the type, which each
module that calls the island imports; the Swift back end registers it with the runtime's
`IslandPayloads` as the crate's root namespace makes its island's entries, which every island call
reads first.

What the island gives back, and what it was lent to change, it gives by value (`wire/give.rs`,
`Give`): a value that holds nothing that moves is written as it encodes, an `io::Error` moves its
payload into the island's keeping, a `FromUtf8Error` gives up its bytes, and a container, a struct
or an enum gives each of its parts the same way (`record_giving`), so what holds an error at any
depth crosses as the error does. A reference to an `io::Error` the island gives back keeps its
payload where it is: the program reads one of its own by its handle, and holds one of the island's
by a reference the island keeps until nothing of the program holds it, one to a payload lent for
the call being to the payload the host keeps. Where it borrows a parameter, the island keeps what
it was lent until the program lets go of each error so shown (`HeldFor::Values`), and so it does
of a `&dyn Error` given back, which the island keeps the same way (`Given::ShownError`). A
`FromUtf8Error` crosses as its bytes, which a reference to one copies, and the other side finds
the error in them again.

A panic the program raises while it formats an error for the island waits until the island has
returned, and goes on from there: the island is told formatting failed. A thread the island
spawned has no program to reach, so it aborts where it reaches an error of the program's.

A native island's errors of the operating system are its host's already. A WebAssembly island
numbers them, and every other constant of its C library and its `libc` crate, as the target the
program is compiled for does (`numbering.md`), and its standard library's `decode_error_kind` and
`error_string` are what the host gives (`os_kind`, `os_text`, `toolchain/host_errors.rs`). So an
island reads `from_raw_os_error`, `raw_os_error` and `libc::ENOENT` as the program does, and an
error's number crosses as it is.
