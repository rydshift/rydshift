// `std::task::Waker` and `std::task::Context`: what tells whoever polls a task to poll it again,
// and what a poll is handed of it.

/// `std::task::Waker`, which any thread may hold and wake, as Rust's is `Send` and `Sync`. One made
/// by `Waker::noop`, or by a program that drives its futures itself, does nothing.
public final class Waker: Sendable {
    let wakeup: (@Sendable () -> Void)?

    public init(_ wakeup: (@Sendable () -> Void)?) {
        self.wakeup = wakeup
    }

    /// `Waker::noop`.
    public static let noop = Waker(nil)

    /// `wake` and `wake_by_ref`.
    public func wake() {
        wakeup?()
    }
}

/// `std::task::Context`.
public final class Context {
    public let waker: Waker

    /// `Context::from_waker`.
    public init(fromWaker waker: Waker) {
        self.waker = waker
    }
}
