// `std::task::Waker` and `std::task::Context`: what tells whoever polls a task to poll it again,
// and what a poll is handed of it.

/// `std::task::Waker`, which any thread may hold and wake, as Rust's is `Send` and `Sync`. One made
/// by `Waker::noop`, or by a program that drives its futures itself, does nothing.
public final class Waker: @unchecked Sendable {
    var wakeup: (@Sendable () -> Void)?

    public init(_ wakeup: (@Sendable () -> Void)?) {
        self.wakeup = wakeup
    }

    /// `Waker::noop`.
    public static let noop = Waker(nil)

    /// `wake` and `wake_by_ref`.
    public func wake() {
        wakeup?()
    }

    public func replace(with other: Waker) -> Waker {
        swap(with: other)
        return other
    }

    public func swap(with other: Waker) {
        Swift.swap(&wakeup, &other.wakeup)
    }
}

/// `std::task::Context`. A `&mut` of one is the object, which an assignment through it changes in
/// place.
public final class Context {
    public var waker: Waker

    /// `Context::from_waker`.
    public init(fromWaker waker: Waker) {
        self.waker = waker
    }

    /// `mem::replace` of the context a `&mut` is, and an assignment through one: it holds
    /// `other`'s waker, and what it held is a context of its own.
    public func replace(with other: Context) -> Context {
        let old = Context(fromWaker: waker)
        waker = other.waker
        return old
    }

    /// `mem::swap` of two contexts.
    public func swap(with other: Context) {
        Swift.swap(&waker, &other.waker)
    }
}
