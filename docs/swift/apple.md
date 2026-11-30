# Apple's platforms

## Frameworks and calls

The back end reaches Apple's platforms (`host/`): a type of a framework is its path, each file
imports the frameworks it names, Foundation and `RydshiftApple`, and a framework the build's
platform does not have is an error where it is named; a call is Swift's own, each operand held in
Rust's order before it is converted, and each value crosses through `RydshiftApple`'s `Bridge`
(`host/conversion.rs`); a closure a binding hands the platform is a closure literal of the
platform's type over the runtime's `Callback`, each call entered through `Boundary`, one called only
during the call dropped once it ends (`host/callback.rs`). What Swift awaits is the runtime's future
of it, `RydshiftApple`'s `awaiting` over an async closure that awaits the call and converts what it
gives, and a Rust future a binding is handed, or a closure it is handed gives, is the runtime's
future of it, one of the crate's polled through its witness (`host/future.rs`).

Apple bindings convert Rust `char` to Swift `Character`; a value coming back must contain one
Unicode scalar.

## Protocols of Swift's

A trait that stands for a protocol of Swift's (`adapter = ..`) is a protocol of its generic
parameters, its witnessed supertraits and the requirements the program calls, beside what makes an
adapter (`_adapt`), and each impl's witness names those members and has its adapter, an `NSObject`
subclass of the main actor's that holds the impl's value, drops it in its `isolated deinit`, and has
a method for each requirement the impl writes and none other, each an entry through `Boundary`
(`host/adapter.rs`, `host/requirement.rs`).

A trait that stands for a protocol a type conforms to itself (`protocol = ..`, SwiftUI's `View`) is
witnessed as any trait is, and its witness says what conforms for a value, `Content`, and makes it
of one handed over (`content`) or lent (`lent`): the value, by an extension of its type that
conforms, or a box of an impl only a box can conform for (`host/direct.rs`). The witnesses of the
platform's own conformances are declared beside the trait's protocol (`host/content/declared.rs`). A
value becomes content only as a binding's receiver or argument, or as what a requirement gives; a
binding's output is converted from its declared Swift representation, and is no content.

What only the platform knows, a struct with `opaque = ..`, is `some P`: a local of it is inferred. A
flow expression that produces one is lowered inside an inferred-result closure and bound where that
closure is called, so no typed storage has to name its hidden type. A protocol with builders makes
content of Rust's tuples and `()` where it crosses to the platform (`host/content/`: `TupleView`,
`EmptyView`), as a builder's argument, a closure of what Rust made, and as what a requirement gives.
An impl of a type of the platform's is a namespace of its own (`impl<n>`), which nothing the
framework declares can collide with.

## The main actor

What runs on the main actor is decided per item (`rydshift_ir`'s `host/swift/isolation/`, applied in
`items/isolated.rs`): an item is the main actor's where it takes or holds a value bound to the main
thread, calls a binding of the main actor's or one Swift awaits, names such an item or a type whose
glue runs there, or uses an isolated conformance, and a trait impl's witness conforms on the main
actor (`@MainActor P`) where a method or a default it takes does, or its trait's impls have
adapters. The witness of a type that conforms to a protocol itself is no actor's: each method is
where its own code says, and a requirement generic code calls is the main actor's where it takes the
main thread's proof or a method that meets it is.

Everything else runs on any thread, and a thread's closure keeps the isolation of the code it is
written in. Code of the main actor's makes what a call through a bound it is handed gives through
the runtime's `Fresh`, as Swift holds what a conformance that may be isolated gives apart from the
caller's values. A static made by code of the main actor's is a main-actor static, including its
lazy first read. A value bound to the main actor may implement `Send` or `Sync`: Swift sends its
handle while every operation remains actor-isolated.

## The platform and its version

It declares two decisions of the program's (`decisions.rs`): `platform`, `macos` (the default),
`ios` or `maccatalyst`; and `deployment`, the oldest version of the platform the program runs on, by
default the runtime's baseline (`ApplePlatform::baseline`, macOS 15 and iOS 18): a call newer than
it runs inside `if #available`, which its token proves, and a detection it covers is `Some` without
asking (`host/call.rs`). A binding the build's platform never has is an error where it is called.
How it reaches Apple's frameworks, and how an app is tested on each platform, is `docs/apple.md`.
