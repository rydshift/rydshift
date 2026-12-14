# The browser

## The platform

`browser/` is not a family of `std` either: it stands between Rust and the platform. `host.js` is
the platform's global object, typed by the generated `globals.ts` (written by `tooling/browser/`, so
nothing depends on TypeScript's `lib.dom`). `Browser.attempt` turns an exception a binding may throw
into its `Result`, and any other into a panic; `Browser.callback` makes a function the platform
calls from a Rust closure, each call an entry into the program (`boundary.ts`: a panic there ends
the program as `main` ends it); the synthetic callback operation evaluates that function and unit
output conversion then yields `undefined`, matching the Rust binding's return; `Browser.promise` is
a future over a promise, `Browser.spawnLocal` polls a future on the event loop, `Browser.detect*`
detect features, and `Browser.gated` reaches a member an engine may lack, which generated code
reaches only with its feature's token.

Feature tokens have no JavaScript value. A host call omits a direct token and omits token members
from dictionaries, while a host result or callback argument reconstructs the Rust proof with each of
its unit fields. A function nested in a host result is wrapped as a Rust closure, converting each
later call's arguments toward JavaScript and its result back toward Rust. Recursive web values use a
named module-local type for their platform shape and named conversion functions in each direction,
so a callback can receive a finite dictionary whose next member is another dictionary of the same
kind. Host calls recursively flatten directly nested argument structs after evaluating their outer
operand once. An inbound union makes every member's test in WebIDL's order, whichever variant it is
of (`host/structures.rs`), with dictionary and record members as the object case after interface,
buffer, callable and iterable members.

## Workers and messages

A web worker entry is exported even when it is private in Rust. Each place a function, or
`mem::drop`, becomes a value of the type a worker is spawned with generates the function's worker
module beside its own module and registers it for the value (`Browser.workerEntry`, by the
function's identity in a `WeakMap`), so a value from anywhere, a parameter, a field or another
crate, spawns the worker it was registered with and every module stays visible to a bundler.

Worker codecs instantiate the fields of generic structs and enums at the message type's concrete
arguments before composing their field codecs (`island/wire.rs`, a `Crossing::Message`); the
standard library's types only a message carries are `island/standard_wire.rs`'s, written by the
runtime's `island/messages.ts`, a hash map's table by `collections/hash-map/store/copy.ts`. An
iterator crosses as what it has left and each adapter's state around it, made again as the runtime
class it was (`island/iterator-messages/`). A standard iterator's type names the iterators it adapts
and the functions it calls (`StdIterator::held_arguments`), so the codec is composed from the type:
what the runtime steps through as its own stepped iterators (a take, a skip, a step, a reverse, a
fuse, a cycle, a peek, a box) hands on its items' codec, and the first part past those is the one
adapter of that codec, whose sources have codecs of their own (`island/stepped_sources.rs`): an
adapter that calls a function (map, filter, scan, flat map and the rest) crosses with the function
by its codec, a chain by a codec per half, an iterator of the program's by its value's codec and its
record, one generic code is handed by the codec it is handed, and set operations, escapes, UTF-16
and UTF-8 iterators, a path's and the environment's iterators, a reader's iterators and a slice's
runs by codecs of their own. A `Cycle` starts again by a clone composed from its decoded source,
each collection's iterator in it cloning its elements at the site the clone that made it did. What
drains, borrows mutably or holds a directory stream is a place, no message's.

A function crosses by the key its module registered it under, a closure by its place's key and what
it captured: a closure a message's type or a codec handed to generic code names, or that an `impl
Trait` hides, is made by a function of its module's of its captures, registered under the key with
their codec, and each closure that function makes is marked with both
(`expressions/closures/crossing.rs`, `island/registered.ts`). A function of type parameters, a
constructor and a trait's method made values in code of none are the module's constants, registered
under their place's key. Each crate writes a module that loads every module of its own that
registers something and the same module of each crate it links, which a worker loads
(`host/functions.rs`).

A closure or a function value written in generic code is registered for each instance of the code
the crate makes, under the place's key and the instance's key, the identities of the layouts the
instance's type parameters have (`Island.instanceValue`, `host/registrations.rs`); the driver lists
the instances before layouts settle (`resolve/crossing_closures.rs`). A generic function of a
library registers a maker of its values at any instance, and each crate that links it registers
those of the instances it makes (`Island.registerMadeClosure`, `Island.registerMadeValues`), matched
by the closure's item path, which every build of the crate gives it. Its root module writes them, and
imports the modules that register the makers first: an instance only an island makes is in a module
nothing else may load (`imports.rs`).

What a standard trait's method of the program's impl takes as its own type parameters crosses by the
codecs a call of the program's names, `fold`'s and `try_fold`'s; any other call, the runtime's own
among them, names none, and the method holds handles in their place (`Island.foldCodec`, `HANDLED`),
as code generic over a type with no bound can only hold such a value, drop it or send it on. A
layout composed of a type parameter's projection and an impl's own parameter is tabled with its
codec, which a message reads by the template and its atoms' layouts (`Island.setTabledCodecs`,
`Island.tabledCodec`, `resolve/layouts/codecs.rs`). A decoded crate value keeps its ordinary runtime
shape, so its generated drop glue runs a destructor just as it does for a value made locally.
