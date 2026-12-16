import Testing
@testable import RydshiftMirror

private func pointedValue() throws(Panic) -> Int32 { 3 }

/// What generated code declares to read a function's address: a field of its function type.
private struct PointedHolder {
    let function: () throws(Panic) -> Int32
}

@Test func aFunctionHasAStableNonzeroAddress() {
    let function: () throws(Panic) -> Int32 = pointedValue
    let first = PointedHolder(function: function)
    let second = PointedHolder(function: function)
    #expect(Memory.address(of: first) != 0)
    #expect(Memory.address(of: first) == Memory.address(of: second))
    let offset: Int32 = 4
    let closure: () throws(Panic) -> Int32 = { offset }
    let copy = closure
    #expect(Memory.address(of: PointedHolder(function: closure)) == Memory.address(of: PointedHolder(function: copy)))
}

@Test func memoryPlaces() throws {
    var left: Int32 = 1
    var right: Int32 = 2
    Memory.swap(&left, &right)
    #expect(left == 2)
    #expect(right == 1)
    #expect(Memory.replace(&left, 7) == 2)
    #expect(left == 7)
    #expect(try Memory.take(&left, Integer<Int32>.Default.self) == 7)
    #expect(left == 0)
}

/// A generic value at the instance its type picked: a class is the same object.
private func picked<Value>(_ value: Value) -> RustString {
    Memory.recast(value, to: RustString.self)
}

@Test func aGenericValueIsRecastToTheTypeItIs() {
    let text = RustString(Str("tide"))
    #expect(picked(text) === text)
    #expect(Memory.recast(Int64(-3), to: Int64.self) == -3)
}
