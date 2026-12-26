import Testing

@testable import RydshiftMirror

/// A struct that holds one of itself, as generated code declares it.
private struct Link {
    var value: Int32
    private var _apart_next: Apart
    var next: Link? {
        get { _apart_next.held(Link?.self) }
        set { _apart_next = Apart(newValue) }
    }

    init(value: Int32, next: Link?) {
        self.value = value
        self._apart_next = Apart(next)
    }
}

/// One that holds itself at another argument, each depth another instantiation.
private struct Layer<Held> {
    var held: Held
    private var _apart_deeper: Apart
    var deeper: Layer<Held?>? { _apart_deeper.held(Layer<Held?>?.self) }

    init(held: Held, deeper: Layer<Held?>?) {
        self.held = held
        self._apart_deeper = Apart(deeper)
    }
}

@Test func aStructHoldsOneOfItsOwnTypeAsAValue() {
    let last = Link(value: 1, next: nil)
    var first = Link(value: 2, next: last)
    let copied = first
    first.next?.value = 3
    #expect(first.next?.value == 3)
    #expect(copied.next?.value == 1)
    #expect(last.value == 1)
    #expect(first.next?.next == nil)
}

@Test func aStructHoldsItselfAtAnotherArgument() {
    let over = Layer<Int32>(held: 1, deeper: Layer<Int32?>(held: 2, deeper: nil))
    #expect(over.deeper?.held == 2)
    #expect(over.deeper?.deeper == nil)
}

extension Link: Equatable {
    static func == (left: Link, right: Link) -> Swift.Bool { left.value == right.value && left.next == right.next }
}

extension Layer: Equatable {
    static func == (_: Layer, _: Layer) -> Swift.Bool { true }
}
