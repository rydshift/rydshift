import Foundation

/// An observer of a notification center's notifications of one name, which calls a Rust closure
/// with each. One posted on the main thread is handed to the closure during the post, as Rust
/// posting it sees; one posted on another thread hops to the main thread, after what the main
/// thread was asked to run before it. The Rust value that holds this stops it, which releases the
/// closure.
@MainActor public final class NotificationTarget: NSObject {
    /// The closure, until the observer stops, where Rust drops its guard.
    var action: ((Notification) -> Void)?

    public init(_ action: @escaping (Notification) -> Void) {
        self.action = action
    }

    /// Calls the closure with `notification`, on the main thread.
    func deliver(_ notification: Notification) {
        // Held for the call, so a stop inside it releases the closure once it returns.
        let running = action
        running?(notification)
    }

    @objc nonisolated func receive(_ notification: Notification) {
        let bound = MainBound((self, notification))
        if Thread.isMainThread {
            MainActor.assumeIsolated { bound.value.0.deliver(bound.value.1) }
        } else {
            DispatchQueue.main.async {
                MainActor.assumeIsolated { bound.value.0.deliver(bound.value.1) }
            }
        }
    }

    /// Observes `center`'s notifications named `name`, from any object.
    public func observe(_ center: NotificationCenter, name: Notification.Name) {
        center.addObserver(self, selector: #selector(receive(_:)), name: name, object: nil)
    }

    /// Stops observing `center`'s notifications named `name`, and releases the closure.
    public func stop(_ center: NotificationCenter, name: Notification.Name) {
        action = nil
        center.removeObserver(self, name: name, object: nil)
    }
}
