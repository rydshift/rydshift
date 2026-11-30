# Apple platforms

Rust translated to Swift reaches Apple's frameworks through `rydshift::apple`: Foundation
beneath, and AppKit, UIKit and SwiftUI above it, each a feature of the `rydshift` crate. A
binding is ordinary Rust with a `rydshift_tool::apple(..)` attribute, as a web binding is ordinary
Rust with `rydshift_tool::web(..)`; natively no value of a platform type exists, so nothing reached
from one runs. A build targets one platform: macOS, iOS or Mac Catalyst.
Rust `char` arguments cross as Swift `Character`; results are accepted only when the character
contains one Unicode scalar.

## Where the bindings come from

AppKit and UIKit are mostly Objective-C headers, which Swift sees through the importer and the
frameworks' API notes. The generator reads neither. It reads what Swift itself makes of them:
the symbol graph of each module, for each platform's SDK.

```bash
xcrun swift-symbolgraph-extract -module-name AppKit -target arm64-apple-macos15.0 \
  -sdk "$(xcrun --sdk macosx --show-sdk-path)" -minimum-access-level public \
  -skip-synthesized-members -output-dir <dir> -module-cache-path <cache>
```

iOS is the same with `-target arm64-apple-ios18.0` and the `iphoneos` SDK. Catalyst is
`-target arm64-apple-ios18.0-macabi` with the macOS SDK, and its UIKit is found under the SDK's
`System/iOSSupport`: `-Fsystem <sdk>/System/iOSSupport/System/Library/Frameworks` and
`-I <sdk>/System/iOSSupport/usr/lib/swift`. SwiftUI's `View`, `Text` and `ViewBuilder` are
SwiftUICore's, a module extracted on its own.

A graph has what a binding needs:

- **The Swift declaration**, as fragments, and its full name with labels
  (`makeKeyAndOrderFront(_:)`), which is what a call writes.
- **Identity.** An Objective-C symbol keeps its USR (`c:objc(cs)NSButton`,
  `c:objc(cs)NSButton(cm)buttonWithTitle:target:action:`); a Swift one has its mangled name
  (`s:7SwiftUI4ViewP`). Either names a symbol across SDK versions and platforms.
- **Availability per platform**, in domains `macOS`, `iOS` and `macCatalyst`, with when each
  symbol was introduced, deprecated or made unavailable. A symbol with none is available
  wherever its module is, as `NSButton` is.
- **Relationships**: `memberOf`, `inheritsFrom`, `conformsTo`, `requirementOf` and
  `optionalRequirementOf`, the last being Objective-C's `@optional`, which a delegate adapter
  needs.

### Isolation

Main-actor isolation is written in the fragments: an attribute `@` then `MainActor`, whose
precise identifier is `s:ScM`. It is written where it is declared and not repeated: `NSView`,
`NSWindow` and `NSResponder` have it and `NSButton` and `NSApplication` do not, since each
inherits it from its superclass. The generator follows `inheritsFrom` to the class that
declares it, and a member of an isolated type is isolated unless its fragments say
`nonisolated`. `View` is `@MainActor @preconcurrency`; most of SwiftUI's modifiers are
`nonisolated` and give `some View`.

### The generator

`pixi run generate:apple` (`tooling/apple/`) writes the modules of `rydshift::apple` that are
generated, each behind a feature of its own: `core_graphics` (CoreGraphics, and the geometry
CoreFoundation declares), `foundation` (Foundation's services, `NSObject`, and Swift's own
`String` as a value, `SwiftString`), `swiftui` (SwiftUICore and SwiftUI, whose implementation detail
SwiftUICore is: a client imports SwiftUI alone, so what SwiftUICore declares is named SwiftUI's,
`SwiftUI.View`), `appkit` (AppKit, on macOS) and
`uikit` (UIKit, on iOS and Catalyst), with the availability tokens they share in `available`.
Foundation is bound as far as it is reached (`scope.ts`). A translated program computes with
Rust's own types, which the runtime implements as Rust's standard library does, so what is bound
of Foundation is what Rust has nothing of, its services (networking, the run loop and its timers
and notifications, what the system keeps for the app and the user, and what is written as the
user's settings say), and the types the other frameworks and those services take and give. Its
data types, and its functions, are left out.

Each module is bound over the ones before it, in that order, so a binding names no type of a later
one; AppKit and UIKit share Objective-C classes, which each binds as its own. Its inputs are pinned to one Xcode build and cached under
`RYDSHIFT_APPLE_INPUTS`, by default `target/apple-inputs`: each module's graphs for each platform,
merged into one model in which a platform has a symbol where its own graph has it, since what that
graph says, and Catalyst has what iOS has where it says nothing of its own.

- **Types.** A class or a structure is a handle, and so is a typed enumeration
  (`NSNotification.Name`), a structure over a raw value its constants make; an Objective-C enumeration or option set is its
  raw value, with a constant of each case; an enum of Swift's whose cases hold nothing is its
  cases; a structure of C's whose fields each cross as a value is a record, and otherwise a
  handle. A type is bound where the baseline has it, and a value's type only where every
  platform does, since its conversion names it. A structure may be generic over parameters each
  held to nothing or to a protocol a trait stands for (`VStack<Content: View>`), and conforms to
  what the graphs say it does of those protocols, where each condition holds one of its
  parameters to one of them. `Swift.String`, which no framework's graph declares, is
  `SwiftString`: a value of Swift's made of Rust's text and read back as Rust's, which is what a
  generic type of the platform's is of where Swift's is of text (`Binding<SwiftString>`).
- **Members.** Each is a binding named by Swift's name in snake case; overloads are told apart by
  their labels, then by what they take, and those still alike are left out. A member that is
  deprecated anywhere, generic, or takes or gives what does not cross is left out too. One Swift
  awaits gives a `Pending` of what it gives, unless it writes through the value it is on, which
  the future would do after the borrow ended; where Swift gives a member at once too, that one is
  bound. The graphs list an Objective-C method that hands what it gives to a completion handler
  only with its handler, so the generator writes the form Swift awaits (`awaited.ts`): the method
  without the handler, giving what the handler is handed, a tuple where it is handed several, and
  throwing where it is handed an error. Swift is asked whether that is the form it imports, and
  where it is, it is bound in place of the one with the handler.
  `CGFloat` crosses as `f64` where Swift converts one to the other, which is where a value of
  one is written; inside an optional or an array of an argument Swift converts none, and the
  binding names the argument (`measured = "spacing"`), whose floats the translation converts
  itself. A value of a type's generic parameter crosses as itself, and a binding that takes or
  gives one no protocol a trait stands for holds is held to `Copy`, since Swift copies what it
  holds of one. A parameter of `Any` takes an
  `&NsObject`, which every class bound is. A requirement of an Objective-C protocol a class
  conforms to (`NSView`'s `identifier`, `UIView`'s `accessibilityIdentifier`) is a member of the
  class nearest the root that conforms, running where the class does; a graph lists it only on
  the protocol.
- **Protocols.** An Objective-C protocol is two items: `any` of it is a handle
  (`AnyNsWindowDelegate`), which a delegate property takes, and a trait (`NsWindowDelegate`) a type
  of Rust's conforms to through an adapter. The trait's methods are the protocol's requirements
  and those of the protocols it inherits but `NSObject`'s, each of the main actor's; one the
  protocol does not require has a body, which runs nothing. A protocol is adoptable where every
  requirement it requires is bound and Swift takes its adapter on each platform; an optional one that is not bound is
  left out, which the platform then sees as one the adapter does not respond to.
- **Swift's protocols.** A protocol of Swift's whose requirements are associated types, each held
  to one protocol, the properties that give them and `init()` (`View`, `Scene`, `App`) is a trait
  a type conforms to itself. Its builder is the one its properties' attribute names, where the
  blocks the builder makes of nothing and of a pack are bound types; what an extension of the
  protocol adds is a method of the trait every conformer has, called on the conformer by value
  (a modifier), or of the conformer's type (`App.main()`), and what it gives of a type generic
  over the conformer is the protocol's opaque type (`SomeView`), which Swift is asked it conforms
  to. Content a builder makes is the value Rust made (`@ViewBuilder content: () -> Content` is
  `content: Content`, `builder = "content"`). A type's own member that meets a requirement is the
  trait's impl.
- **Raw values** are in no graph: a program the generator compiles and runs on the Mac reads
  each.
- **Swift is asked.** Each binding becomes a probe, a function that makes its call as a
  translation does, typed as a translation holds each value and in a file that imports only what
  a translation imports, type-checked for each platform the binding is on. One Swift reports
  anything of is left out, with what it said.

What is left out, and why, is `tooling/apple/skipped.txt`, which the generator writes.

## Bindings

A binding says what it is in Swift with `#[cfg_attr(rydshift, rydshift_tool::apple(..))]`:

- **Types.** A struct is a framework's class (`class = "Foundation.NSString"`, with
  `main_actor` where the class is the main actor's) or structure (`structure =
  "Foundation.URL"`), or what the runtime has: `error` (Swift's `any Error`), `platform` and
  `main_thread`. Its one field is `Absent`, so no value of it exists natively. A struct of one
  integer is a raw value (`raw = "Foundation.NSString.CompareOptions"`, `options` where every raw
  value makes one); a fieldless enum is a Swift enum's cases (`cases = ..`, each variant's
  `case = ..`); a struct of fields is a Swift structure's members (`record = ..`, each field's
  `member = ..`).
- **Members.** A function is an operation, named with its labels as Swift writes a full name:
  `init = "init(string:)"`, `method = "components(separatedBy:)"`, `static_method`,
  `function = "Foundation.NSTemporaryDirectory()"`, `property` and `static_property` (with
  `set` to write one), `subscript = "subscript(_:)"`, and `upcast`, `downcast`, `identical`,
  `identity`. `throws` gives `Result<T, Error>`, and `async`, of what Swift awaits, a
  `Pending` of what it gives (`Pending<Result<T, Error>>` with both); `main_actor` or `nonisolated` says where it
  runs when its type does not; `module = "CoreGraphics"` names the module that declares the
  member where its type's does not, since Swift finds a member only where the file that calls it
  imports its module (`CGRect` is CoreFoundation's, and `insetBy(dx:dy:)` CoreGraphics'). A
  member of a record is called on the value its fields make.
- **Values.** A value crosses as itself where Rust's representation is Swift's (handles,
  `bool`, integers and floats of Swift's width); text and bytes are copied each way, as Swift's
  `String` and `Data`; a `usize` is a framework's `Int` count; an option is Swift's optional, a vector or slice an array, a 128-bit integer Swift's `Int128` or
  `UInt128`, and a tuple Swift's tuple of what each part crosses as (of one part, the part, which
  is all Swift's tuple of one part is). What a binding gives is a value, never a borrow, and is made once
  before its parts are read. A value the program hands that the platform cannot hold (a count
  past `Int`, a raw value of no case) panics where the binding is called; one Rust gives back to
  the platform calling into it, and one the platform gives that Rust's type cannot hold (a
  negative count, a case of no variant), ends the process, as Rust has no panic for either.

A closure the platform calls is a parameter `Box<dyn FnMut(A) -> R>` (or `Fn`, or `FnOnce`), and
the binding says when it is called with `callback = ".."`, which the generator reads off Swift's
type of it. A shared borrow is of the converted callback parameter and lasts for that invocation:

- `during`: during the call and not after, a closure that does not escape. It is dropped once
  the call ends.
- `main`: later, where it was handed from, a closure that escapes and is not `Sendable`. Only a
  binding of the main actor hands one, so that is the main thread.
- `hopped`: later, on whatever thread the platform likes, a `Sendable` closure. Each call hops to
  the main thread before Rust runs, in the order the platform made them. What it is handed is not
  touched while it crosses, and is made Rust's only on the main thread. The closure
  returns from the main thread synchronously when Swift's callback gives a value.

A call is an entry into the program (`RydshiftApple`'s `Boundary`): a panic there has no Rust frame
to unwind into and ends the process as one that leaves `main` does. The runtime's `Callback`
ends the process on a call Rust's types rule out: an `FnMut` while it runs, an `FnOnce` a second
time, any once what it owns is dropped. An
`FnOnce` drops what it owns as its call ends, since the call consumes it; any other the platform
keeps is dropped when the platform lets go of it, on the main thread.

### Protocols and adapters

A delegate, a data source, or anything else the platform calls by a protocol is a Rust value
whose type implements the protocol's trait: `impl NsWindowDelegate for Closer`, writing the
requirements it answers. `AnyNsWindowDelegate::new(main, value)` makes its adapter, an object of
the platform protocol. The trait's absent ordinary translation is not a dependency failure for
such an impl because the protocol adapter is its translation.
a class the Swift back end writes for the impl, `NSObject`'s subclass, that holds the value and
has a method for each requirement the impl writes and none other: the platform asks a delegate
whether it responds to a requirement, and does what it does without one where it does not. Each
method is an entry into the program through `Boundary`, handed `MainThread` and what the
platform hands as Rust's, and gives back what the impl's method gives. The handle is what keeps
the adapter: AppKit and UIKit hold a delegate weakly, so the value is dropped when Rust drops
the last handle and the platform lets go of it, on the main thread.

The attribute of the trait is `adapter = "AppKit.NSWindowDelegate"`, of each method
`requirement = "windowShouldClose(_:)"`, and of the binding that makes an adapter `adapt`, on a
function of `MainThread` and a value of its type parameter bounded by the trait, which gives the
handle (`protocol = "AppKit.NSWindowDelegate"`). A requirement takes `&self`, since the platform
may call the adapter again while a method runs, then its proofs, then the arguments its name
labels. When Rust calls a requirement an impl leaves out, ordinary trait dispatch runs the
requirement's Rust default body. The adapter still omits that requirement, so the platform uses
its own default. The trait's protocol has the requirements the program calls and no other, each a
part of the trait reached on its own (`rydshift_ir/src/reach.rs`), since each names types of the
platform's that may be newer than the oldest version a build runs on. Each impl has a nominal adapter class nested in its witness, including a generic
impl whose adapter carries its type and witness parameters. An adapter is the main actor's, and
so is the impl's witness.

### Swift's protocols, and what only the platform knows

A protocol of Swift's own, SwiftUI's `View`, is a trait with `protocol = "SwiftUI.View"`, which a
type conforms to itself, as Swift's types do. Generic code over it is handed a witness of it as of
any trait (`func framed<V, Witness1: View>(..) where Witness1.Value == V`), and holds Rust's value:
the witness's `Content` is what conforms to the protocol for one, which `content` makes of a value
where it crosses to the platform, and `lent` of one its owner keeps (`host/content/`). So generic
code may hold, collect, lend, give back and drop a view as any value. A witness of a type Swift
alone names is inferred from the value beside it (`View_Itself<_>`).

What conforms for a value of the crate's is the value, where the back end writes an extension of its
type that conforms, with a member for each requirement the impl writes, a property where the
requirement says `property` (`requirement = "body", property`). An extension names a type at its
own parameters alone and copies as Swift does, so an impl of a type at some of its arguments, one
whose witness is handed another impl, a constant or a glue, and one of a type whose drop runs
something of Rust's has a box in its witness instead (`host/direct.rs`): a struct, since SwiftUI
takes no class as a view, that holds the value and a `Release`, which drops it once the platform
lets go of the last copy. Where the protocol is SwiftUI's, the boxed type is a `DynamicProperty`, by
which SwiftUI finds the state it holds. A value that holds text, a vector or a cell conforms itself,
since every copy reaches the same storage. Each method of such an impl runs where its own code says,
and its witness on any thread; the extension is the main actor's where a requirement of the
protocol is. The platform's own conformances,
which native code needs to type-check, are not translated: a proof by one is
`ProofSource::Platform`, and its witness is declared beside the trait's protocol.

A structure of the platform's may be generic (`VStack<Content>`): the struct that stands for it
is generic at its parameters, in their order, and Swift's type is at the same arguments. Content a
result builder takes is Rust's own: a protocol's attribute names what its builder makes of a tuple
and of `()` (`tuple = "SwiftUI.TupleView", empty = "SwiftUI.EmptyView"`), and where a value
crosses to the platform as content, a binding's argument the attribute names (`builder =
"content"`) or what a requirement of the protocol gives, a tuple is the builder's tuple of what
it holds, `()` its empty view and an optional Swift's optional of what it holds. The argument is a
closure that gives the content Rust made, in Rust's order, so no builder reorders or skips what
Rust evaluates. So `VStack<(Text, Text)>` is `VStack<TupleView<(Text, Text)>>`. Rust holds content
as tuples everywhere else, and the bindings' conformances of tuples, `()` and options, which
native code needs, are the builder's and not translated.

Every conformer has what an extension of the protocol adds: a binding that is a method of the
trait, with a body that runs nothing natively, is called on the value it is called on, which
crosses as itself (`view.padding(..)`), or, a static method, on the conformer's type, the call's
first type argument (`TestgroundApp::main(main)` is `TestgroundApp.main()`, which runs a SwiftUI
app). A requirement named `init()` is an initializer, the trait's function of the proofs alone
that gives `Self`: the extension's `init()` sets `self` to what the impl's function makes,
through `Boundary`, as SwiftUI makes an app as it launches.

A structure's argument at a parameter such a protocol bounds is what conforms for it: of a type
parameter a projection of its bound, `StdAssociatedType::Content`, which no Rust names, and of any
other type what the proofs the crate's calls and requirements hand on say (`index/contents.rs`).
Generic code calls a requirement on the witness, as any trait's method, which for a type of the
platform's calls the platform's own, and one that gives what conforms to such a protocol too
(`body`) on the value's content, since only the platform names its type.

SwiftUI tells views apart by their identity, which keeps what it holds of each, its state, as
views are put before it or taken away. `rydshift::apple::keyed::Keyed` is a `ForEach` of views,
each told apart by an `i64` id Rust gives it, which Swift hashes as Rust compares it: its `new`
gives `None` where two views share an id, which SwiftUI could not tell apart. A body that
chooses between two views gives `rydshift::apple::either::Either` of them, whose body is a `switch`
SwiftUI's builder makes its conditional content of, so SwiftUI tells the two apart as it tells
apart the branches of an `if` of Swift's.

What a binding gives as `impl View` is a type only SwiftUI knows: a struct with `opaque =
"SwiftUI.View"` (`SomeView`), which the binding gives natively and which every opaque type of the
platform's reveals, is Swift's `some SwiftUI.View`. An `impl View` that hides any other type, a
stack or a view of the crate's, is that type to every caller. A function that gives one gives `some View`
and a local bound to one is inferred. Only the declaration that gives an opaque type can spell
it, so a closure bound by a `let` that takes or gives one is a local function of Swift's, generic
over each it takes, and a value of one declared before it is made is an error at the binding (`tooling/fixtures/fail/swiftui_opaque_types.rs`). Rust-only bounds beside its Swift protocols
are proved by Rust and do not appear in Swift.

### Actions, timers and notifications

A control's action is a selector sent to a target, which neither Rust nor a closure is.
`rydshift::apple::actions::{appkit, uikit}::on_action` hands the control `RydshiftApple`'s
`ActionTarget`, an object that calls a `main` callback, and gives a guard, `Action`, which keeps
it: AppKit holds a control's target weakly. Dropping the guard detaches the target, where the
control still sends to it, and drops the closure. UIKit's is the control's primary action.
`rydshift::apple::timers` is the same over `RydshiftApple`'s `TimerTarget`: a `Timeout` or an
`Interval` on the main run loop, in its common modes, whose guard invalidates the timer and drops
the closure, as `rydshift::web::timers`' do. `rydshift::apple::notifications::observe` hands a
notification center `NotificationTarget`, which hands each notification of a name to a closure:
during the post where it is posted on the main thread, and after a hop to it otherwise.

A UIKit app is started by `rydshift::apple::application::run(main, connect)`: UIKit makes an
app's delegates itself, of classes it is named, so they are `RydshiftApple`'s, and `connect` makes
the window of each scene that connects, which the scene's delegate keeps.

### Views of AppKit's and UIKit's in SwiftUI

`rydshift::apple::hosted` puts a view of AppKit's or UIKit's in SwiftUI's content:
`HostedNsView::new(main, make, update)` on the Mac and `HostedUiView` on iOS and Mac Catalyst,
`RydshiftApple`'s `NSViewRepresentable` and `UIViewRepresentable` over two closures. SwiftUI calls
`make` once it shows the view and `update` with it each time it updates the content it is in, as
the Representable protocols do; a body that makes a new one each time hands the update what that
body saw. A crate translated for the Mac and for iOS says which it is for with a feature of its
own, which each platform's `rydshift.toml` enables (`features = ["appkit"]`), and the testground's
script writes one package of every platform's translation, what differs under the platform's
`#if`. Code for Apple's platforms, and not the web, matches on `cfg(rydshift_platform = "apple")`,
which every crate a back end that reaches them compiles is given; a crate declares it to cargo
beside `cfg(rydshift)` (`check-cfg = ['cfg(rydshift_platform, values("web", "apple"))']`).

### Futures

What Swift awaits is a Rust future, `rydshift::apple::task::Pending<T>`, a struct with `pending`:
the runtime's future of what the operation gives, which `RydshiftApple`'s `awaiting` makes. Its
first poll starts the call as a task of the main actor's, which converts what the call gives and
wakes the waker of the latest poll; a drop before then cancels the task, and a future never polled
never starts it. Its `Future` is the platform's own, so nothing of the impl is translated, and any
thread may poll it; its closures are called later, on the main thread.

`spawn_local(main, future)` polls a future on the main run loop once the loop comes to it, again
each time its waker wakes, and drops it once it is ready, as an executor drops what it ran. A
future of the crate's is polled through the witness of its `Future` and dropped by its glue
(`Future.polling`). `rydshift::apple::tasked::Tasked` is SwiftUI's `task`: each time the view
appears, its closure makes a future, which a task of the view polls until it is ready, and drops
where SwiftUI cancels the task as the view goes. A panic in any of these polls ends the process,
as one that leaves `main` does.

The conformance runner drives an async entry as a program that blocks on it would, with a waker
that does nothing, and turns the main run loop between polls (`RydshiftApple`'s `Entries`), so
what a future waits on there runs.

Natively, what reaches the platform through no value of it takes a proof that no native code
has: `Platform`, which `Platform::detect()` gives in every translation, or `MainThread`. Its
body calls the proof's `never`, which returns nothing, since no proof exists.

### Availability

The runtime supports macOS 15 and iOS and Mac Catalyst 18 onwards, its baseline. What came
later is reached with a token: a struct with `token, available = "macOS 26.0, iOS 26.0,
macCatalyst 26.0"`, whose `detect_available` gives `Some` where the platform the program runs on
has it (`#available`), and a binding with `available = ..` newer than the baseline takes a token
whose availability covers it. A platform the text does not name never has it. A type's
`available` says only where it is: one newer than the baseline cannot be named in code that runs
on the baseline, so it is an error.

The Swift back end's `deployment` decision is the oldest version of the build's platform the
program runs on, by default the baseline. A call newer than it runs inside `if #available`, which
the token proves holds, and a detection it covers is `Some` without asking; a binding that the
build's platform never has is an error where it is called.

## Isolation in generated code

AppKit, UIKit and SwiftUI run on the main thread, and Swift 6 holds code to that. What runs on
the main actor is decided per item (`rydshift_ir`'s `host/swift/isolation/`): an item is the main
actor's where it takes or holds a value bound to the main thread, calls a binding of the main
actor's or one Swift awaits, names such an item, or uses an isolated conformance. A witness of
such a trait impl is an isolated conformance (`@MainActor DebugWitness`, SE-0470), which the
runtime's nonisolated generic functions take as they take any other. Everything else runs on any
thread, so a thread code of the main actor's starts calls it, and a thread's closure keeps the
isolation of the code it is written in. A static whose initializer runs there is a main-actor
static, so its lazy first read and initialization also run there.

Rust has no actors, so which code may touch a main-actor binding is a value: `MainThread`, a
platform type no native code has. `MainThread::detect()` is `Thread.isMainThread`, and the
platform hands one to what it calls on main: an app's construction, a view's `body`, a delegate
method, a callback it delivers on main. A binding to a main-actor member whose receiver is not
itself main-actor takes one. A main-actor class is a sendable handle in Swift: Rust may mark the
struct that stands for it `Send`, while every operation that touches the object remains isolated
to the actor.

A view is a struct of the crate's that conforms to `View`. Its `body` is the impl's, a static
function of the witness, called through the runtime's boundary, where a panic ends the process
as one that leaves `main` does:

```swift
extension crate.ui {
    @MainActor public struct Counter {
        public var count: SwiftUI.State<Swift.Int32>
    }

    @MainActor public enum impl0 {
        public static func body(_ this: crate.ui.Counter, _ main: MainThread) throws(Panic) -> some SwiftUI.View {
            let count = this.count
            let label = SwiftUI.Text(verbatim: "Count: \(count.wrappedValue)")
            let add = SwiftUI.Button("Add" as Swift.String, action: Boundary.action { () throws(Panic) in
                count.wrappedValue = count.wrappedValue &+ 1
            })
            return SwiftUI.VStack(content: { SwiftUI.TupleView((label, add)) }).padding(16.0)
        }
    }
}

extension crate.ui.Counter: SwiftUI.View {
    public var body: some SwiftUI.View {
        Boundary.view { () throws(Panic) in try crate.ui.impl0.body(self, MainThread()) }
    }
}
```

The view's content is built by the Rust as it runs, in its order, and handed to SwiftUI as
values: `TupleView` for a tuple, so no result builder reorders or skips what Rust evaluates.
`Text(verbatim:)` keeps a Rust string from being looked up as a localization key. This compiles
with `-swift-version 6 -warnings-as-errors` for macOS 15, the iOS 18 Simulator and Catalyst 18.

## Testing in the platform

A binding is tested by the app that uses it, driven through its interface by XCUITest:
`xcodebuild test` on each platform's destination, finding controls by accessibility identifier.
`tooling/testground/apple` has three, which the test runner runs as `project/apple/<destination>`
on macOS: an AppKit app (`pixi run apple:test:macos`), a UIKit app, which
runs on iOS and Mac Catalyst (`pixi run apple:test:ios`, `apple:test:catalyst`), and a SwiftUI
app, which runs on all three (`pixi run apple:test:swiftui:macos`, `apple:test:swiftui:ios`,
`apple:test:swiftui:catalyst`), a target for the Mac and one for iOS and Catalyst. Each task
translates the app's crate, generates its project and runs its UI tests. Each app has a project
of its own: Xcode resolves one graph of packages for a project, and the two translations are
packages of the same modules. The UIKit app is translated for iOS and for Catalyst, the SwiftUI
app for the Mac too, and one package serves them only where the translations are the same. Xcode
builds it with the toolchain `.swift-version` pins, which swiftly installs where Xcode finds
toolchains and Xcode knows by its identifier alone (`-toolchain`), in the session's environment
without pixi's, whose compiler variables Xcode would read as build settings, and resolves its
packages with the package manager of its own Swift, so the runtime's manifest is of a version that
one reads. swift.org's toolchain has no libraries of Mac Catalyst's, so a Catalyst app is compiled
by its `swiftc` (`SWIFT_EXEC`) and linked by Xcode's `clang` against the SDK's.

A UI test of the SwiftUI app launches it with no window restored, since the Mac opens none where
the launch before left one of a scene this one does not have. The case it shows, of views of the
crate's nested in each other, is named by `TESTGROUND_CASE` in its environment, and each case is a
launch of its own, so one SwiftUI cannot draw fails its own test alone.

- **macOS**: `-destination 'platform=macOS'`. A UI test drives the Mac only in Automation Mode,
  which asks for a password each time unless it was enabled once with
  `sudo automationmodetool enable-automationmode-without-authentication`. Without it the runner
  fails with "Timed out while enabling automation mode."
- **iOS**: `-destination 'platform=iOS Simulator,name=<device>'`, the first iPhone simulator
  installed unless `RYDSHIFT_IOS_SIMULATOR` names one.
- **Mac Catalyst**: `-destination 'platform=macOS,variant=Mac Catalyst'`, from a target with
  `SUPPORTS_MACCATALYST = YES` whose platforms are `iphoneos iphonesimulator`. A target that also
  lists `macosx` builds natively for the Mac and offers no Catalyst destination, and a setting
  passed to `xcodebuild` does not change the destinations a project offers. So the testground's
  UIKit app, which runs on iOS and Catalyst, is a target apart from its AppKit one. Catalyst
  needs Automation Mode as macOS does. Xcode signs a Catalyst test runner with the hardened
  runtime, which loads only code of its own team, and code signed to run locally has none: the
  runner refuses the test bundle unless the target sets `ENABLE_HARDENED_RUNTIME = NO`.

A test reads what a text shows as each platform's accessibility gives it: on macOS a static
text's string is its element's `value`, and on iOS and Catalyst its `label`.
