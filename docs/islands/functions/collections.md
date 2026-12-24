# Collections and shared allocations

Every collection crosses as it is laid out, so it is the same collection on the other side and none
of the program's comparisons or hashes runs to make it again. An ordered
collection crosses as the shape of its tree and its entries in order (`wire/ordered.rs`), since
which keys a search compares follows that shape. A hash map or set crosses as its hasher, the size
of an entry, its buckets and its entries: in the order they were inserted where the hasher is
`RandomState`, as both sides keep such a table, and bucket by bucket with the control bytes where
it is any other, whose entries are where their hashes put them (`wire/hashed.rs`). Every island's
standard library is one the driver compiles with tables that can be taken apart and made again that
way (`toolchain/tables/`). A deque crosses as its elements and where in its buffer they begin, a
linked list as its elements, a binary heap as the vector it is in, and a range that ran out as one
that did (`wire/sequences.rs`, `wire/wrapped.rs`). A tuple crosses whatever it holds: the codec is
written for each length over eight that a crate's values hold (`wire/tuples.rs`). An `Rc`, an `Arc` or a `Weak` crosses
as one allocation the program and the island share, by a link either side names it by
(`wire/shared.rs`, `island/shared.ts`, `IslandShared.swift`). Each side keeps a copy of the value,
and the island holds a phantom reference for each strong and weak one the program holds, so the
counts, `get_mut`, `make_mut`, `try_unwrap`, `Weak::upgrade` and the drop are Rust's: the side that
lets go of the last strong reference drops the value, and the other lets go of its copy without a
destructor. The program writes the value once, the first time it writes the link, and a value
changes only through its one strong reference, so a side that holds a strong reference holds the
value as it is, and one that holds none takes the bytes the other hands it over its copy. The
program tells the island of each reference it makes or lets go of, one at a time (`shared_hold`,
`Change`), and a reference it hands over is one of the phantoms, so changes told in any order come
to the same counts: the Swift runtime marks an allocation shared under its link's lock
(`RcCounts`), and the island keeps what the program tells of a link it has not read yet until it
reads it (`Pending`). What a shared reference lends holds its allocations for the call, and the
island holds each as the program's again once it is over (`lending`). The cells and other shared
allocations in the value are parts of the island's copy from then on (`hasParts`): they come back
with the last strong reference, where the program let go of it, or where the program is to change
the value, which parts the allocation from the island first (`sever`).

An `Rc<dyn Trait>` or an `Arc<dyn Trait>` of a `'static` trait object is one allocation too, whose
value is an object of either side's (`wire/objects.rs`, `island/objects.ts`,
`IslandObjects.swift`). For each such trait object the driver writes two functions into the
crate's values module (`adapters/objects.rs`): an island function generic over the object,
which the program generates as the maker of a holder of its objects, and whose proxy is what the
island holds them as; and a function of the program's that makes the object of the island value
the program holds an object of the island's as. Both sides hold the allocation at the trait
object, so a link is read at one type. The program writes its object as an entry of the holder,
for as long as the island holds the allocation; the island reads it into an allocation of its
proxy, which it marks as one of the program's. The island writes an allocation it marked as the
proxy's entry, and any other as an entry of an island value that does not own the object
(`Held::Shown`), whose stand-in the program holds. The side that made the object drops it: the
island lets go of a proxy without dropping the program's object, which the program drops with the
allocation, and lets go of the entry it showed of an object of its own once the allocation is
freed. An object that borrows for a lifetime of its own does not cross this way yet.

A shared allocation behind a shared
reference the island gives back or hands a program's method is shown: written as one given is,
the program reads it without holding any of it (`showing`, `lending`), and the island keeps where
its value is, which a reference the program then makes of it is made of while the program holds
no other. An allocation linked to one crate's island crosses to another crate's island where it
is (`shared/foreign.rs`, `IslandSharedElsewhere.swift`): the program asks the first for its
pointer, or, where it moves the reference, for one of the references the first holds for it, and
writes the second the pointer, which counts nothing more. A reference the second gives back is one
of its own links, which the program, asking where it is, finds is one it lent: the second
surrenders it and the first adopts it, so the program holds the one allocation by the first's
link. A cell whose value one crate's island has is lent to another
crate's island where it is: every crate's island is in the program's memory, so the program asks
the first where the cell is and the values it is the first cell of there (`Act::Where`), and
writes the cell to the second as that address (`cells/foreign.rs`, `IslandForeignCells.swift`),
which sends nothing of it home.
