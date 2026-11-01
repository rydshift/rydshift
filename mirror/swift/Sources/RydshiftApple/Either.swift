import SwiftUI

/// One of two views, as a `switch` of SwiftUI's builder makes it: SwiftUI tells the two apart, so
/// what it holds of the one shown is its own. It conforms to `View` in an extension, so that only
/// its `body` is the main actor's and any thread may make one.
public struct Either<First: View, Second: View> {
    private enum Shown {
        case first(First)
        case second(Second)
    }

    private let shown: Shown

    public init(first: First) {
        shown = .first(first)
    }

    public init(second: Second) {
        shown = .second(second)
    }
}

extension Either: View {
    public var body: some View {
        switch shown {
        case .first(let view): view
        case .second(let view): view
        }
    }
}
