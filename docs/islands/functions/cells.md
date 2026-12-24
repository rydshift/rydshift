# Cells, and values the island keeps in boxes

A `Cell` or a `RefCell` crosses by value as what it holds and how it is borrowed. Lent, or in a
shared allocation, it is one cell whose value is in the island, under a number (`wire/cells.rs`,
`island/cells.ts`, `IslandCells.swift`): the program's own cell asks the island for each read,
write and borrow (`cell_act`) while it is linked. A `RefCell` hands the program its value for as
long as the program borrows it mutably, and one lent while the program borrows it is borrowed as
often in the island, by guards the program lets go of. Once the loan is over what the cell holds
goes home among the news the host reads after the call (`cell_news`), so what an island changed
before it panicked stays changed. The cells of a call go home together
(`wire/cells/homeward.rs`): each keeps its address until the last has gone, so one that refers to
another writes it by its number, whichever goes first. A reference in a cell refers to a value the island keeps for the
rest of the run, once for each value (`wire/interned.rs`), as nothing says how long the cell holds
it. What changes through one changes in cells, which are lent for the rest of the run: the island
keeps the value once for its cells, and finds it again by them, so both sides reach one cell.
A mutable reference in a cell crosses as the place it refers to (`wire/cells/referred.rs`,
`island/changing.ts`, `IslandChanging.swift`): a number, then what is there. The island keeps what
a place of the program's holds in a box for the rest of the run, and writes it back under its
number, which the program puts in the place: the value moves out of the box as it goes, so an
`Rc` or a `Weak` there counts once, and the next read writes one into the box again. A place of
the island's is numbered by its address and shown, as the island owns what is there, and what the
program writes back under that number goes there. Where the cell moves into the call
the program waits for the place among the news, which the island writes as the call is over, as
Rust's borrow of the place ends with it. Its holder lets go of it in the batch the cells of the
call go home in, after them, or in the batch of the last loan of a cell it lent, as that ends
(`Homes`, `cells::over`, `Act::Unloan`), so a cell the place refers to is written by its number.

A cell, or a value with cells in it, lent beside a value that holds it is the one that value
holds: the export reads each parameter after every other whose type may hold what it refers to,
and the program writes them in that order (`ReadOrder`, `crossing/order.rs`), so the island finds
it lent already where it reads it.

An atomic of a `bool` or an integer, a `OnceCell`, a `OnceLock`, a `Mutex` and a
`RwLock` are cells the same way (`wire/cells/`, `island/sync-cells.ts`, `IslandSyncCells.swift`).
By value each crosses as its state: a lock as how leaked guards hold it and whether it is poisoned,
then its value. Lent, a number names the same cell to every thread, and the borrows a thread holds
of it, the guards of a lock, are that thread's own. An atomic loads and stores in the island and
does every read-modify-write as a compare-exchange there until one holds. A once cell reads its
value once it is set, as it never changes after, and sets it only where it is empty; a `OnceLock`
the program initializes while a thread of the island's does runs both closures, and keeps the
first value set. The program takes a lock in the island, waiting there for its threads, and has
the value for as long as it holds the lock exclusively, or a copy while it reads it; it puts the
value back as it lets go, which poisons the lock where it was panicking. A lock the program holds
as it lends it holds nothing in the island until the program lets go.

Another thread's call that lends one of these again while it is lent takes a loan of it first, and
gives it back as it ends (`wire/cells/loans.rs`, `IslandLoans.swift`). It is lent from when the
first call writes it, before the island has it, so a thread the island tells of no such cell asks
again until the cell is there or home. The thread that took the loan knows the cell by its number
too, as what its call changes may hold it.

A value the island keeps is in a box an `Arc` or an `Rc` of it is made of where it is, so one the
program shares never moves (`handle::give`, `Held::kept`). So is one whose size only a pointer to it
knows; let go of, it moves into a box of its own, and a weak reference to one the program dropped
before the island saw it is made of the metadata the program wrote after its counts, in an allocation
of the value's layout whose value nothing drops (`held/wide.rs`). One inside another value the program
shares is read into the island's copy as its bits, and its box, its home, is freed as the
allocation's value comes back or is let go of (`wire/homes.rs`). Where nothing changes it through a
shared reference, the bits at home are the same value, which the program goes on reading there. One
that may change has one place at a time, so the program's address leads to where it is from the
moment it is read until it is home again (`Walker::kept`, `homes::moved`): in a shared allocation
until the value comes back, and in what is lent for a call until the call is over. A frame of the
island outside that call may hold a reference into its home meanwhile, which the program's code
reaches only in a call out of the island: for each such call the value is copied home, and back
where it is once the call returns (`homes::Out`), so both places hold what the last one left. An `io::Error`
whose payload the island keeps is read the same way, as the very error it is (`error::copied`).
