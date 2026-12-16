import Testing

@testable import RydshiftMirror

/// One byte, as the generated code declares a layout it knows.
private enum ByteLayout: TypeLayoutKind {
    static var layout: SortLayout { SortLayout(size: 1, copy: true, freeze: true) }
    static var dropFree: Swift.Bool { true }
    static var rust: RustLayout { RustLayout(size: 1, align: 1) }
    static func name() -> Str { Str("u8") }
    static func id() -> TypeId { TypeId(low: 1, high: 1) }
}

/// Four bytes.
private enum WordLayout: TypeLayoutKind {
    static var layout: SortLayout { SortLayout(size: 4, copy: true, freeze: true) }
    static var dropFree: Swift.Bool { true }
    static var rust: RustLayout { RustLayout(size: 4, align: 4) }
    static func name() -> Str { Str("u32") }
    static func id() -> TypeId { TypeId(low: 4, high: 4) }
}

/// A method reads the innermost frame that names it, and an inner one shadows an outer's entry.
@Test func aMethodReadsTheInnermostFrameThatNamesIt() {
    let byte = TabledLayout(of: ByteLayout.self)
    let word = TabledLayout(of: WordLayout.self)
    let read = LayoutFrames.framing([("fold", [byte])]) { () -> [Swift.Int] in
        LayoutFrames.framing([("hash", [word])]) { () -> [Swift.Int] in
            [LayoutFrames.framed("fold", 0).rust.size, LayoutFrames.framed("hash", 0).rust.size]
        }
    }
    #expect(read == [1, 4])
    let shadowed = LayoutFrames.framing([("fold", [byte])]) { () -> Swift.Int in
        LayoutFrames.framing([("fold", [word])]) { () -> Swift.Int in LayoutFrames.framed("fold", 0).rust.size }
    }
    #expect(shadowed == 4)
}

/// A frame is gone once its call ends, whether it returns or panics.
@Test func aFrameIsGoneOnceItsCallEnds() {
    let byte = TabledLayout(of: ByteLayout.self)
    LayoutFrames.framing([("fold", [byte])]) { () in }
    #expect(ThreadState.current.layoutFrames.isEmpty)
    let thrown = Result { () throws(Panic) -> Void in
        try LayoutFrames.framing([("fold", [byte])]) { () throws(Panic) -> Void in
            throw Panic("panicked", at: testPanicLocation)
        }
    }
    #expect(throws: Panic.self) { try thrown.get() }
    #expect(ThreadState.current.layoutFrames.isEmpty)
}
