import SwiftUI

/// One of two views, as a `switch` of SwiftUI's builder makes it: SwiftUI tells the two apart, so
/// what it holds of the one shown is its own.
public struct Either<First: View, Second: View>: View {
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

    public var body: some View {
        switch shown {
        case .first(let view): view
        case .second(let view): view
        }
    }
}
