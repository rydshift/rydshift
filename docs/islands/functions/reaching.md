# What an island function is

A set-aside item that cannot be an island function, and whose local callers are all items, is
called by those callers inside the island, and each caller is the export in its place: rustc
instantiates generic code there, so no generic value crosses the boundary, and only what the
caller takes and gives crosses (`select/promote.rs`). A public one of a dependency, a function
or a method of a type's own impl, is reached the same way by each crate that names it: its
library lists it as code only an island runs (`Library::island_only`), and an item of another
crate that names one is set aside with it (`Classification::island_callers`), an export at its
own types in the program's island. So is one that names an item a linked crate could not
translate (`Library::failures`), which the island compiles as it is: regress's `Regex::with_flags`
reaches memchr's searcher, whose vectors of the x86 target nothing translated has, and the crates
above call it from the island. A method of a trait's impl is reached through the trait only
where something calls generic code with a bound that requires the trait of the impl's type at
arguments the impl may have, as `PartialEq<Value>` for `&str` answers no `&str: PartialEq<&str>`
(`classify/bounds.rs`), makes
a trait object of the trait of a value of the type, or, for `main`'s `Termination`, returns one,
or where such a bound or trait object requires it in turn, through the trait's supertraits and
what the impl rustc selects asks, as `io::Error::new`'s `Into<Box<dyn Error>>` requires the
payload's `Error` through the standard library's `From` (`classify/implied.rs`): those reach it,
with what calls it, a blanket impl by any bound on its trait (`Scanned::bounds`).
So a dependency's is code only an island runs like its public functions, and the crates that
reach it call it from their island. A destructor, which every drop reaches, an item a module names
outside any item, and a public item of the package, which the program's own code names
(`Audience`), are still reached only through an export of their own.

A generic function the program's own code calls is an island function where a proxy can stand
for each of its type parameters (`docs/whitepaper/generic-islands.md`): the island compiles it
once, at a proxy that holds a value of the program's by its entry and implements each trait the
parameter's bounds require by calling the program's implementation through the host
(`classify/crossing/proxies/`, `shim/proxies.rs`, `wire/proxy.rs`). The resolver writes, in the
island function's own typing environment, a closure of the program's implementation of each
method the proxies forward, numbered as the shim numbers them (`calls/proxied.rs`,
`Island::proxied`), and the back end hands those with the call. A parameter bound by `Fn`,
`FnMut` or `FnOnce` is a proxy too, whose methods call the program's function value with each
argument of the call's tuple. Where no proxy can stand for a
parameter, the function is set aside with what calls it, as above, and the diagnostic says why.
