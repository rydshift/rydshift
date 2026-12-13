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
owned it, as one it was lent stays the program's. The program holds one the island keeps by its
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
the call being to the payload the host keeps. So it is refused where it may borrow a parameter
lent for the call alone (`Why::ShowsLent`), and so is a `&dyn Error` given back, which the island
keeps the same way (`Given::ShownError`, `Why::BorrowsLent`). A `FromUtf8Error` crosses as its
bytes, which a reference to one copies, and the other side finds the error in them again.

A panic the program raises while it formats an error for the island waits until the island has
returned, and goes on from there: the island is told formatting failed. A thread the island
spawned has no program to reach, so it aborts where it reaches an error of the program's.

A native island's errors of the operating system are its host's already. A WebAssembly island's
standard library is compiled with what makes them its host's (`toolchain/host_errors.rs`): where
WASI's number of a failed call enters an error it becomes the host's (`errno`, `err2io`, a thread's
start and join, a socket's `take_error`), what compares an error's number with one of WASI's names
compares it with the host's number of that name, and an error's kind and text are what the host gives (`os_code`,
`os_kind`, `os_text`). So an island reads `from_raw_os_error` and `raw_os_error` as the program
does, and an error's number crosses as it is. The constants of the `libc` crate and C's `errno` are
WASI's, as a constant cannot be read from the host: mio, tokio and socket2 compare an error's number
with the host's number of such a constant, and errno and rustix convert theirs where one becomes
an `io::Error` or is read from one (`island/patched/`, by `os_code` and `os_errno`). Code that
compares `raw_os_error` with a constant of `libc` itself compares two numberings; `kind` compares
them all.
