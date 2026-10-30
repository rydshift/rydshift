import SwiftUI

#if canImport(AppKit) && !targetEnvironment(macCatalyst)
    import AppKit

    /// A view of AppKit's in SwiftUI's content: `make` makes it once SwiftUI shows it, and `update`
    /// is handed it each time SwiftUI updates the content it is in. Both are Rust closures.
    public struct HostedNSView: NSViewRepresentable {
        private let make: MainBound<() -> NSView>
        private let update: MainBound<(NSView) -> Void>

        public init(make: @escaping () -> NSView, update: @escaping (NSView) -> Void) {
            self.make = MainBound(make)
            self.update = MainBound(update)
        }

        public func makeNSView(context: Context) -> NSView {
            make.value()
        }

        public func updateNSView(_ view: NSView, context: Context) {
            update.value(view)
        }
    }
#endif

#if canImport(UIKit)
    import UIKit

    /// A view of UIKit's in SwiftUI's content: `make` makes it once SwiftUI shows it, and `update`
    /// is handed it each time SwiftUI updates the content it is in. Both are Rust closures.
    public struct HostedUIView: UIViewRepresentable {
        private let make: MainBound<() -> UIView>
        private let update: MainBound<(UIView) -> Void>

        public init(make: @escaping () -> UIView, update: @escaping (UIView) -> Void) {
            self.make = MainBound(make)
            self.update = MainBound(update)
        }

        public func makeUIView(context: Context) -> UIView {
            make.value()
        }

        public func updateUIView(_ view: UIView, context: Context) {
            update.value(view)
        }
    }
#endif
