/// An integer's bits and bytes, each as the standard library's method of the same name.
extension Integer {
    @inlinable
    public static func countOnes(_ value: Number) -> UInt32 {
        UInt32(value.nonzeroBitCount)
    }

    @inlinable
    public static func countZeros(_ value: Number) -> UInt32 {
        UInt32((~value).nonzeroBitCount)
    }

    @inlinable
    public static func leadingZeros(_ value: Number) -> UInt32 {
        UInt32(value.leadingZeroBitCount)
    }

    @inlinable
    public static func trailingZeros(_ value: Number) -> UInt32 {
        UInt32(value.trailingZeroBitCount)
    }

    @inlinable
    public static func leadingOnes(_ value: Number) -> UInt32 {
        UInt32((~value).leadingZeroBitCount)
    }

    @inlinable
    public static func trailingOnes(_ value: Number) -> UInt32 {
        UInt32((~value).trailingZeroBitCount)
    }

    /// The bits turned by `count` modulo the width, those that leave one end entering at the
    /// other.
    @inlinable
    public static func rotateLeft(_ value: Number, _ count: UInt32) -> Number {
        let turn = Int(count % UInt32(Number.bitWidth))
        return turn == 0 ? value : (value &<< Number(turn)) | lowered(value, Number.bitWidth - turn)
    }

    @inlinable
    public static func rotateRight(_ value: Number, _ count: UInt32) -> Number {
        let turn = Int(count % UInt32(Number.bitWidth))
        return turn == 0 ? value : lowered(value, turn) | (value &<< Number(Number.bitWidth - turn))
    }

    /// `value`'s bits moved `count` places toward the low end, zeros entering at the high end
    /// whatever its sign.
    @usableFromInline
    static func lowered(_ value: Number, _ count: Int) -> Number {
        Number(truncatingIfNeeded: Number.Magnitude(truncatingIfNeeded: value) >> count)
    }

    @inlinable
    public static func swapBytes(_ value: Number) -> Number {
        value.byteSwapped
    }

    @inlinable
    public static func reverseBits(_ value: Number) -> Number {
        var remaining = Number.Magnitude(truncatingIfNeeded: value)
        var reversed: Number.Magnitude = 0
        for _ in 0..<Number.bitWidth {
            reversed = (reversed << 1) | (remaining & 1)
            remaining >>= 1
        }
        return Number(truncatingIfNeeded: reversed)
    }

    @inlinable
    public static func toLeBytes(_ value: Number) -> [UInt8] {
        let bits = Number.Magnitude(truncatingIfNeeded: value)
        return (0..<(Number.bitWidth / 8)).map { (index: Int) in
            UInt8(truncatingIfNeeded: bits >> (index * 8))
        }
    }

    @inlinable
    public static func toBeBytes(_ value: Number) -> [UInt8] {
        toLeBytes(value).reversed()
    }

    /// `to_be`: the integer with its bytes in big-endian order, swapped on a little-endian target.
    @inlinable
    public static func toBe(_ value: Number) -> Number {
        value.bigEndian
    }

    @inlinable
    public static func toLe(_ value: Number) -> Number {
        value.littleEndian
    }

    /// `from_be`: the integer whose big-endian bytes `value` holds.
    @inlinable
    public static func fromBe(_ value: Number) -> Number {
        Number(bigEndian: value)
    }

    @inlinable
    public static func fromLe(_ value: Number) -> Number {
        Number(littleEndian: value)
    }

    @inlinable
    public static func toNeBytes(_ value: Number) -> [UInt8] {
        #if _endian(little)
            toLeBytes(value)
        #else
            toBeBytes(value)
        #endif
    }

    @inlinable
    public static func fromLeBytes(_ bytes: [UInt8]) -> Number {
        var bits: Number.Magnitude = 0
        for (index, byte) in bytes.enumerated() {
            bits |= Number.Magnitude(byte) << (index * 8)
        }
        return Number(truncatingIfNeeded: bits)
    }

    @inlinable
    public static func fromBeBytes(_ bytes: [UInt8]) -> Number {
        fromLeBytes(bytes.reversed())
    }

    @inlinable
    public static func fromNeBytes(_ bytes: [UInt8]) -> Number {
        #if _endian(little)
            fromLeBytes(bytes)
        #else
            fromBeBytes(bytes)
        #endif
    }
}

extension Integer where Number: UnsignedInteger {
    @inlinable
    public static func isPowerOfTwo(_ value: Number) -> Swift.Bool {
        value.nonzeroBitCount == 1
    }

    @inlinable
    public static func isMultipleOf(_ value: Number, _ divisor: Number) -> Swift.Bool {
        divisor == 0 ? value == 0 : value % divisor == 0
    }

    /// As Rust's: one more than all the bits below the highest of `value - 1`, where that is not
    /// the highest bit of the type.
    @inlinable
    public static func checkedNextPowerOfTwo(_ value: Number) -> Number? {
        let below = saturatingSub(value, 1)
        if below.leadingZeroBitCount == 0 { return nil }
        return 1 << (Number.bitWidth - below.leadingZeroBitCount)
    }

    /// `next_power_of_two` with overflow checks, which Rust's reports as `MAX + 1`.
    @inlinable
    public static func nextPowerOfTwo(_ value: Number) throws(Panic) -> Number {
        guard let power = checkedNextPowerOfTwo(value) else {
            try Panics.raise(
                "attempt to add with overflow", at: IntegerPanicLocations.nextPowerOfTwo(Number.self))
        }
        return power
    }

    @inlinable
    public static func wrappingNextPowerOfTwo(_ value: Number) -> Number {
        checkedNextPowerOfTwo(value) ?? 0
    }
}
