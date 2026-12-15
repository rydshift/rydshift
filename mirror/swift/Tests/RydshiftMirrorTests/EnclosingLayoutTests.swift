// The layout of a value whose type ends in an unsized one: each case is a value rustc measures
// with `size_of_val` and `align_of_val`, on a 64-bit target.

import Testing

@testable import RydshiftMirror

private func laid(_ size: Swift.Int, _ align: Swift.Int) -> RustLayout {
    RustLayout(size: size, align: align)
}

@Test func theTailIsLaidAfterThePrefixAtItsAlignment() {
    // `Wrap { turns: u8, value: dyn Debug }` made of a `u8`, a `u64`, a `()` and a `[u16; 3]`.
    #expect(RustLayout.enclosing(laid(1, 1), 1, 1, 0) == laid(2, 1))
    #expect(RustLayout.enclosing(laid(8, 8), 1, 1, 0) == laid(16, 8))
    #expect(RustLayout.enclosing(laid(0, 1), 1, 1, 0) == laid(1, 1))
    #expect(RustLayout.enclosing(laid(6, 2), 1, 1, 0) == laid(8, 2))
}

@Test func theWholeIsRoundedUpToThePrefixsAlignment() {
    // `Pair { first: u64, second: u16, rest: dyn Debug }` made of a `u32`, then in a `Wrap`.
    let inner = RustLayout.enclosing(laid(4, 4), 10, 8, 0)
    #expect(inner == laid(16, 8))
    #expect(RustLayout.enclosing(inner, 8, 1, 0) == laid(24, 8))
    // The same `Pair` of five bytes, and a `Wrap` of no `u32`.
    #expect(RustLayout.enclosing(RustLayout.unsized(laid(1, 1), 5), 10, 8, 0) == laid(16, 8))
    #expect(RustLayout.enclosing(RustLayout.unsized(laid(4, 4), 0), 1, 1, 0) == laid(4, 4))
}

@Test func aPackedStructCapsItsTailsAlignment() {
    // `#[repr(C, packed(2))] Packed { flag: u8, tail: [u32] }` of three.
    #expect(RustLayout.enclosing(RustLayout.unsized(laid(4, 4), 3), 1, 2, 2) == laid(14, 2))
    // `packed(1)` lays the tail right after the prefix.
    #expect(RustLayout.enclosing(laid(8, 8), 3, 1, 1) == laid(11, 1))
}
