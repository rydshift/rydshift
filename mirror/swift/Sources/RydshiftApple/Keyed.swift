import SwiftUI

/// Views SwiftUI tells apart by the ids Rust gives them, as `ForEach` does: a view keeps what
/// SwiftUI holds of it, its state, as views are put before it or taken away. It conforms to `View`
/// in an extension, so that only its `body` is the main actor's and any thread may make one.
public struct Keyed<Content: View> {
    private let rows: [Row]

    private struct Row: Identifiable {
        let id: Int64
        let content: Content
    }

    /// The rows of `ids` and `content`, each id its view's, or `nil` where two views share an id or
    /// the two are not as many: SwiftUI could not tell those views apart.
    public init?(ids: [Int64], content: [Content]) {
        guard ids.count == content.count, Set(ids).count == ids.count else {
            return nil
        }
        rows = zip(ids, content).map { id, view in Row(id: id, content: view) }
    }
}

extension Keyed: View {
    public var body: some View {
        ForEach(rows) { row in row.content }
    }
}
