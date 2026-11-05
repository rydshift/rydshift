/// An integer's bits and bytes, each as the standard library's method of the same name.
extension Integer {
    @inlinable
    public static func countOnes(_ value: T) -> UInt32 {
        UInt32(value.nonzeroBitCount)
    }

    @inlinable
    public static func countZeros(_ value: T) -> UInt32 {
        UInt32((~value).nonzeroBitCount)
    }

    @inlinable
    public static func leadingZeros(_ value: T) -> UInt32 {
        UInt32(value.leadingZeroBitCount)
    }

    @inlinable
    public static func trailingZeros(_ value: T) -> UInt32 {
        UInt32(value.trailingZeroBitCount)
    }

    @inlinable
    public static func leadingOnes(_ value: T) -> UInt32 {
        UInt32((~value).leadingZeroBitCount)
    }

    @inlinable
    public static func trailingOnes(_ value: T) -> UInt32 {
        UInt32((~value).trailingZeroBitCount)
    }

    /// The bits turned by `count` modulo the width, those that leave one end entering at the
    /// other.
    @inlinable
    public static func rotateLeft(_ value: T, _ count: UInt32) -> T {
        let turn = Int(count % UInt32(T.bitWidth))
        return turn == 0 ? value : (value &<< T(turn)) | lowered(value, T.bitWidth - turn)
    }

    @inlinable
    public static func rotateRight(_ value: T, _ count: UInt32) -> T {
        let turn = Int(count % UInt32(T.bitWidth))
        return turn == 0 ? value : lowered(value, turn) | (value &<< T(T.bitWidth - turn))
    }

    /// `value`'s bits moved `count` places toward the low end, zeros entering at the high end
    /// whatever its sign.
    @usableFromInline
    static func lowered(_ value: T, _ count: Int) -> T {
        T(truncatingIfNeeded: T.Magnitude(truncatingIfNeeded: value) >> count)
    }

    @inlinable
    public static func swapBytes(_ value: T) -> T {
        value.byteSwapped
    }

    @inlinable
    public static func reverseBits(_ value: T) -> T {
        var remaining = T.Magnitude(truncatingIfNeeded: value)
        var reversed: T.Magnitude = 0
        for _ in 0..<T.bitWidth {
            reversed = (reversed << 1) | (remaining & 1)
            remaining >>= 1
        }
        return T(truncatingIfNeeded: reversed)
    }

    @inlinable
    public static func toLeBytes(_ value: T) -> [UInt8] {
        let bits = T.Magnitude(truncatingIfNeeded: value)
        return (0..<(T.bitWidth / 8)).map { (index: Int) in
            UInt8(truncatingIfNeeded: bits >> (index * 8))
        }
    }

    @inlinable
    public static func toBeBytes(_ value: T) -> [UInt8] {
        toLeBytes(value).reversed()
    }

    /// `to_be`: the integer with its bytes in big-endian order, swapped on a little-endian target.
    @inlinable
    public static func toBe(_ value: T) -> T {
        value.bigEndian
    }

    @inlinable
    public static func toLe(_ value: T) -> T {
        value.littleEndian
    }

    /// `from_be`: the integer whose big-endian bytes `value` holds.
    @inlinable
    public static func fromBe(_ value: T) -> T {
        T(bigEndian: value)
    }

    @inlinable
    public static func fromLe(_ value: T) -> T {
        T(littleEndian: value)
    }

    @inlinable
    public static func toNeBytes(_ value: T) -> [UInt8] {
        #if _endian(little)
            toLeBytes(value)
        #else
            toBeBytes(value)
        #endif
    }

    @inlinable
    public static func fromLeBytes(_ bytes: [UInt8]) -> T {
        var bits: T.Magnitude = 0
        for (index, byte) in bytes.enumerated() {
            bits |= T.Magnitude(byte) << (index * 8)
        }
        return T(truncatingIfNeeded: bits)
    }

    @inlinable
    public static func fromBeBytes(_ bytes: [UInt8]) -> T {
        fromLeBytes(bytes.reversed())
    }

    @inlinable
    public static func fromNeBytes(_ bytes: [UInt8]) -> T {
        #if _endian(little)
            fromLeBytes(bytes)
        #else
            fromBeBytes(bytes)
        #endif
    }
}

extension Integer where T: UnsignedInteger {
    @inlinable
    public static func isPowerOfTwo(_ value: T) -> Swift.Bool {
        value.nonzeroBitCount == 1
    }

    @inlinable
    public static func isMultipleOf(_ value: T, _ divisor: T) -> Swift.Bool {
        divisor == 0 ? value == 0 : value % divisor == 0
    }

    /// As Rust's: one more than all the bits below the highest of `value - 1`, where that is not
    /// the highest bit of the type.
    @inlinable
    public static func checkedNextPowerOfTwo(_ value: T) -> T? {
        let below = saturatingSub(value, 1)
        if below.leadingZeroBitCount == 0 { return nil }
        return 1 << (T.bitWidth - below.leadingZeroBitCount)
    }

    /// `next_power_of_two` with overflow checks, which Rust's reports as `MAX + 1`.
    @inlinable
    public static func nextPowerOfTwo(_ value: T) throws(Panic) -> T {
        guard let power = checkedNextPowerOfTwo(value) else {
            try Panics.raise(
                "attempt to add with overflow", at: IntegerPanicLocations.nextPowerOfTwo(T.self))
        }
        return power
    }

    @inlinable
    public static func wrappingNextPowerOfTwo(_ value: T) -> T {
        checkedNextPowerOfTwo(value) ?? 0
    }
}
