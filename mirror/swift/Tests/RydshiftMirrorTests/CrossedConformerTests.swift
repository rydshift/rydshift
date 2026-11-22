import Testing

@testable import RydshiftMirror

// A crossed conformer crossed back to its original's side is the object it holds, so a box of an
// object a view of a place holds keeps the object it held however often its changes are made the
// source's.

private protocol Bumped {
    var count: Int32 { get }
    mutating func bump()
}

private struct PlainBumped: Bumped {
    var count: Int32
    mutating func bump() { count += 1 }
}

private struct CrossedBumped: Bumped, CrossedConformer {
    var original: any Bumped
    var count: Int32 { original.count }
    mutating func bump() { original.bump() }
    var crossedOriginal: Any { original }
}

private func crossedBumped(_ object: any Bumped) -> any Bumped {
    CrossedObject.made(object) { (made: any Bumped) in CrossedBumped(original: made) as any Bumped }
}

@Test func aConformerCrossedBackIsTheObjectItHolds() {
    let box = Box<any Bumped>(PlainBumped(count: 1))
    let view = box.placed(crossedBumped, crossedBumped)
    view.value.bump()
    view.value.bump()
    #expect(box.value is PlainBumped)
    #expect(box.value.count == 3)
    #expect(view.value is CrossedBumped)
    #expect((view.value as? CrossedBumped)?.original is PlainBumped)
}
