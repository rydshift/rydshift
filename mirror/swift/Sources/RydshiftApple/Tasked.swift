import RydshiftMirror
import SwiftUI

/// A view that runs a Rust future while it is shown, as SwiftUI's `task` runs its action: each time
/// the view appears, `action` makes a future, polled until it is ready or the view goes, which
/// cancels the task and drops the future.
public struct Tasked<Content: View>: View {
    private let content: Content
    private let action: MainBound<() -> RydshiftMirror.Future<()>>

    public init(_ content: Content, _ action: @escaping () -> RydshiftMirror.Future<()>) {
        self.content = content
        self.action = MainBound(action)
    }

    public var body: some View {
        let action = action
        content.task { await completed(action.value()) }
    }
}
