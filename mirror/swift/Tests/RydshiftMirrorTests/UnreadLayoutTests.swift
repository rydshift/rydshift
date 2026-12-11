import Testing

@testable import RydshiftMirror

/// Generic code handed `Layout` holds it without reading it, as a call through a trait holds what
/// it hands for an impl it does not select.
private func held<Layout: TypeLayoutKind>(_: Layout.Type) -> Swift.Int {
    1
}

@Test func anUnreadLayoutIsHandedWithoutBeingRead() {
    #expect(held(UnreadLayout.self) == 1)
}

@Test func readingAnUnreadLayoutEndsTheProcess() async {
    let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
        _ = UnreadLayout.layout.size
    }
    #expect(endedWith(ended, "only for an impl it does not select was read"))
    let named = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
        _ = UnreadLayout.name()
    }
    #expect(endedWith(named, "only for an impl it does not select was read"))
}
