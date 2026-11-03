@usableFromInline
enum IntegerPanicLocations {
    @usableFromInline
    static func sum<Value>(_ type: Value.Type) -> Location {
        switch type {
        case is Swift.Int8.Type: StdLocations.current.iterators.integerSumI8Overflow
        case is Swift.Int16.Type: StdLocations.current.iterators.integerSumI16Overflow
        case is Swift.Int32.Type: StdLocations.current.iterators.integerSumI32Overflow
        case is Swift.Int64.Type: StdLocations.current.iterators.integerSumI64Overflow
        case is Swift.Int128.Type: StdLocations.current.iterators.integerSumI128Overflow
        case is Swift.Int.Type: StdLocations.current.iterators.integerSumIsizeOverflow
        case is Swift.UInt8.Type: StdLocations.current.iterators.integerSumU8Overflow
        case is Swift.UInt16.Type: StdLocations.current.iterators.integerSumU16Overflow
        case is Swift.UInt32.Type: StdLocations.current.iterators.integerSumU32Overflow
        case is Swift.UInt64.Type: StdLocations.current.iterators.integerSumU64Overflow
        case is Swift.UInt128.Type: StdLocations.current.iterators.integerSumU128Overflow
        case is Swift.UInt.Type: StdLocations.current.iterators.integerSumUsizeOverflow
        default: unsupported(type)
        }
    }

    @usableFromInline
    static func product<Value>(_ type: Value.Type) -> Location? {
        switch type {
        case is Swift.Int8.Type: StdLocations.current.iterators.integerProductI8Overflow
        case is Swift.Int16.Type: StdLocations.current.iterators.integerProductI16Overflow
        case is Swift.Int32.Type: StdLocations.current.iterators.integerProductI32Overflow
        case is Swift.Int64.Type: StdLocations.current.iterators.integerProductI64Overflow
        case is Swift.Int128.Type: StdLocations.current.iterators.integerProductI128Overflow
        case is Swift.Int.Type: StdLocations.current.iterators.integerProductIsizeOverflow
        case is Swift.UInt8.Type: StdLocations.current.iterators.integerProductU8Overflow
        case is Swift.UInt16.Type: StdLocations.current.iterators.integerProductU16Overflow
        case is Swift.UInt32.Type: StdLocations.current.iterators.integerProductU32Overflow
        case is Swift.UInt64.Type: StdLocations.current.iterators.integerProductU64Overflow
        case is Swift.UInt128.Type: StdLocations.current.iterators.integerProductU128Overflow
        case is Swift.UInt.Type: StdLocations.current.iterators.integerProductUsizeOverflow
        default: nil
        }
    }

    @usableFromInline
    static func fromStrRadix<Value>(_ type: Value.Type) -> Location {
        switch type {
        case is Swift.Int8.Type: StdLocations.current.library.integerFromStrRadixI8
        case is Swift.Int16.Type: StdLocations.current.library.integerFromStrRadixI16
        case is Swift.Int32.Type: StdLocations.current.library.integerFromStrRadixI32
        case is Swift.Int64.Type: StdLocations.current.library.integerFromStrRadixI64
        case is Swift.Int128.Type: StdLocations.current.library.integerFromStrRadixI128
        case is Swift.Int.Type: StdLocations.current.library.integerFromStrRadixIsize
        case is Swift.UInt8.Type: StdLocations.current.library.integerFromStrRadixU8
        case is Swift.UInt16.Type: StdLocations.current.library.integerFromStrRadixU16
        case is Swift.UInt32.Type: StdLocations.current.library.integerFromStrRadixU32
        case is Swift.UInt64.Type: StdLocations.current.library.integerFromStrRadixU64
        case is Swift.UInt128.Type: StdLocations.current.library.integerFromStrRadixU128
        case is Swift.UInt.Type: StdLocations.current.library.integerFromStrRadixUsize
        default: unsupported(type)
        }
    }

    @usableFromInline
    static func pow<Value>(_ type: Value.Type) -> Location {
        switch type {
        case is Swift.Int8.Type: StdLocations.current.library.integerPowI8Overflow
        case is Swift.Int16.Type: StdLocations.current.library.integerPowI16Overflow
        case is Swift.Int32.Type: StdLocations.current.library.integerPowI32Overflow
        case is Swift.Int64.Type: StdLocations.current.library.integerPowI64Overflow
        case is Swift.Int128.Type: StdLocations.current.library.integerPowI128Overflow
        case is Swift.Int.Type: StdLocations.current.library.integerPowIsizeOverflow
        case is Swift.UInt8.Type: StdLocations.current.library.integerPowU8Overflow
        case is Swift.UInt16.Type: StdLocations.current.library.integerPowU16Overflow
        case is Swift.UInt32.Type: StdLocations.current.library.integerPowU32Overflow
        case is Swift.UInt64.Type: StdLocations.current.library.integerPowU64Overflow
        case is Swift.UInt128.Type: StdLocations.current.library.integerPowU128Overflow
        case is Swift.UInt.Type: StdLocations.current.library.integerPowUsizeOverflow
        default: unsupported(type)
        }
    }

    @usableFromInline
    static func abs<Value>(_ type: Value.Type) -> Location {
        switch type {
        case is Swift.Int8.Type: StdLocations.current.library.integerAbsI8Overflow
        case is Swift.Int16.Type: StdLocations.current.library.integerAbsI16Overflow
        case is Swift.Int32.Type: StdLocations.current.library.integerAbsI32Overflow
        case is Swift.Int64.Type: StdLocations.current.library.integerAbsI64Overflow
        case is Swift.Int128.Type: StdLocations.current.library.integerAbsI128Overflow
        case is Swift.Int.Type: StdLocations.current.library.integerAbsIsizeOverflow
        default: unsupported(type)
        }
    }

    @usableFromInline
    static func nonZeroNeg<Value>(_ type: Value.Type) -> Location {
        switch type {
        case is Swift.Int8.Type: StdLocations.current.library.nonZeroNegI8Overflow
        case is Swift.Int16.Type: StdLocations.current.library.nonZeroNegI16Overflow
        case is Swift.Int32.Type: StdLocations.current.library.nonZeroNegI32Overflow
        case is Swift.Int64.Type: StdLocations.current.library.nonZeroNegI64Overflow
        case is Swift.Int128.Type: StdLocations.current.library.nonZeroNegI128Overflow
        case is Swift.Int.Type: StdLocations.current.library.nonZeroNegIsizeOverflow
        default: unsupported(type)
        }
    }

    @usableFromInline
    static func nextPowerOfTwo<Value>(_ type: Value.Type) -> Location {
        switch type {
        case is Swift.UInt8.Type: StdLocations.current.library.integerNextPowerOfTwoU8Overflow
        case is Swift.UInt16.Type: StdLocations.current.library.integerNextPowerOfTwoU16Overflow
        case is Swift.UInt32.Type: StdLocations.current.library.integerNextPowerOfTwoU32Overflow
        case is Swift.UInt64.Type: StdLocations.current.library.integerNextPowerOfTwoU64Overflow
        case is Swift.UInt128.Type: StdLocations.current.library.integerNextPowerOfTwoU128Overflow
        case is Swift.UInt.Type: StdLocations.current.library.integerNextPowerOfTwoUsizeOverflow
        default: unsupported(type)
        }
    }

    @usableFromInline
    static func unsupported<Value>(_ type: Value.Type) -> Never {
        fatalError("rydshift: standard-library panic location requested for an unsupported integer type")
    }
}
