import Foundation

#if canImport(AppKit) && !targetEnvironment(macCatalyst)
    import AppKit

    /// What a control sends its action to: an object that calls a Rust closure. AppKit holds a
    /// control's target weakly, so the Rust value that holds this keeps it, and detaches it.
    @MainActor public final class ActionTarget: NSObject {
        /// The closure, until the target is detached: the platform may keep the object past that,
        /// in an autorelease pool, and the closure is dropped where Rust drops its guard.
        var action: (() -> Void)?

        public init(_ action: @escaping () -> Void) {
            self.action = action
        }

        @objc func send(_ sender: Any?) {
            // Held for the call, so a detach inside it releases the closure once it returns.
            let running = action
            running?()
        }

        /// Makes this the target of `control`'s action.
        public func attach(to control: NSControl) {
            control.target = self
            control.action = #selector(send(_:))
        }

        /// Stops `control` sending its action here, where it still does, and releases the closure.
        /// It reads the control's action, which is no object: a target read back may be
        /// autoreleased.
        public func detach(from control: NSControl) {
            action = nil
            guard control.action == #selector(send(_:)) else { return }
            control.target = nil
            control.action = nil
        }
    }
#elseif canImport(UIKit)
    import UIKit

    /// What a control sends its primary action to: an object that calls a Rust closure. The Rust
    /// value that holds this keeps it, and detaches it.
    @MainActor public final class ActionTarget: NSObject {
        /// The closure, until the target is detached: the platform may keep the object past that,
        /// in an autorelease pool, and the closure is dropped where Rust drops its guard.
        var action: (() -> Void)?

        public init(_ action: @escaping () -> Void) {
            self.action = action
        }

        @objc func send(_ sender: Any?) {
            // Held for the call, so a detach inside it releases the closure once it returns.
            let running = action
            running?()
        }

        /// Makes this a target of `control`'s primary action.
        public func attach(to control: UIControl) {
            control.addTarget(self, action: #selector(send(_:)), for: .primaryActionTriggered)
        }

        /// Stops `control` sending its primary action here, and releases the closure.
        public func detach(from control: UIControl) {
            action = nil
            control.removeTarget(self, action: #selector(send(_:)), for: .primaryActionTriggered)
        }
    }
#endif
