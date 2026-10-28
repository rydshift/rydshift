import Foundation

/// A timer on the main run loop that calls a Rust closure: once after a delay, or every interval.
/// A scheduled timer holds its target, so the Rust value that holds this invalidates it, which
/// releases the closure. It runs in the run loop's common modes, so it fires while a menu tracks
/// or a window resizes, as an event loop's timer does.
@MainActor public final class TimerTarget: NSObject {
    /// The closure, until the timer is invalidated, where Rust drops its guard.
    var action: (() -> Void)?
    var timer: Timer?

    public init(_ action: @escaping () -> Void) {
        self.action = action
    }

    @objc func fire(_ timer: Timer) {
        // Held for the call, so an invalidation inside it releases the closure once it returns.
        let running = action
        running?()
    }

    /// Calls the closure once, `seconds` from now.
    public func once(after seconds: Double) {
        schedule(Timer(timeInterval: seconds, target: self, selector: #selector(fire(_:)), userInfo: nil, repeats: false))
    }

    /// Calls the closure every `seconds`, the first time `seconds` from now.
    public func every(_ seconds: Double) {
        schedule(Timer(timeInterval: seconds, target: self, selector: #selector(fire(_:)), userInfo: nil, repeats: true))
    }

    func schedule(_ timer: Timer) {
        RunLoop.main.add(timer, forMode: .common)
        self.timer = timer
    }

    /// Stops the timer, where it has not stopped, and releases the closure.
    public func invalidate() {
        action = nil
        timer?.invalidate()
        timer = nil
    }
}
