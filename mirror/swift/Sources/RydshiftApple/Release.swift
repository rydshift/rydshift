import Foundation
import RydshiftMirror

/// What drops a Rust value once the platform lets go of the last copy of what holds it: a value the
/// platform copies as Swift does, where dropping it runs something of Rust's. It drops on the main
/// thread, where the platform holds it.
@MainActor public final class Release {
    private let run: @MainActor () -> Void

    public nonisolated init<Value>(_ value: Value, _ drop: @escaping @MainActor (Value) throws(Panic) -> Void) {
        nonisolated(unsafe) let held = value
        run = { Boundary.entered { () throws(Panic) in try drop(held) } }
    }

    isolated deinit {
        run()
    }
}
