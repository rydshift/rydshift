/// Vectored io: `IoSlice`, the bytes it views as an `ArraySlice`, and `IoSliceMut`, a `MutSlice`
/// of them, moved past what a read or a write took as Rust moves them.
public enum IoSlices {
    /// `IoSlice::advance`: the buffer moved past `count` bytes, which it must hold.
    public static func advance(_ buffer: MutRef<ArraySlice<UInt8>>, _ count: Swift.UInt) throws(Panic) {
        let held = buffer.value
        guard Swift.UInt(held.count) >= count else {
            try Panics.raise("advancing IoSlice beyond its length", at: StdLocations.current.text.ioSliceAdvance)
        }
        buffer.value = held.dropFirst(Swift.Int(count))
    }

    /// `IoSliceMut::advance`: the buffer, still a view of what it borrows, moved past `count` bytes.
    public static func advanceMut(_ buffer: MutRef<MutSlice<UInt8>>, _ count: Swift.UInt) throws(Panic) {
        let held = buffer.value
        guard Swift.UInt(held.count) >= count else {
            try Panics.raise("advancing IoSliceMut beyond its length", at: StdLocations.current.text.ioSliceMutAdvance)
        }
        buffer.value = held.window(Swift.Int(count)..<held.count)
    }

    /// How many of `lengths` `count` bytes pass whole, and what is left of `count` past them.
    static func passed(_ lengths: [Swift.Int], _ count: Swift.UInt) -> (Swift.Int, Swift.Int) {
        var remove = 0
        var left = count
        for length in lengths {
            guard left >= Swift.UInt(length) else { break }
            left -= Swift.UInt(length)
            remove += 1
        }
        return (remove, Swift.Int(left))
    }

    /// `IoSlice::advance_slices`: the buffers `count` bytes pass dropped from the front of the run
    /// the place holds, and the first left moved past what is left of `count`.
    public static func advanceSlices(_ buffers: MutRef<MutSlice<ArraySlice<UInt8>>>, _ count: Swift.UInt) throws(Panic) {
        let run = buffers.value
        let (remove, left) = passed((0..<run.count).map { value in run[value].count }, count)
        let rest = run.window(remove..<run.count)
        buffers.value = rest
        guard rest.count > 0 else {
            if left != 0 {
                try Panics.raise("advancing io slices beyond their length", at: StdLocations.current.text.ioSlicesAdvance)
            }
            return
        }
        rest[0] = rest[0].dropFirst(left)
    }

    /// `IoSliceMut::advance_slices`, each buffer left a view of what it borrows.
    public static func advanceSlicesMut(_ buffers: MutRef<MutSlice<MutSlice<UInt8>>>, _ count: Swift.UInt) throws(Panic) {
        let run = buffers.value
        let (remove, left) = passed((0..<run.count).map { value in run[value].count }, count)
        let rest = run.window(remove..<run.count)
        buffers.value = rest
        guard rest.count > 0 else {
            if left != 0 {
                try Panics.raise("advancing io slices beyond their length", at: StdLocations.current.text.ioSlicesMutAdvance)
            }
            return
        }
        let first = rest[0]
        rest[0] = first.window(left..<first.count)
    }

    /// The bytes every buffer holds.
    static func total(_ buffers: ArraySlice<ArraySlice<UInt8>>) -> Swift.Int {
        buffers.reduce(0) { value, other in value + other.count }
    }

    /// `write_all_vectored` of a writer that writes each buffer once, failing where one is not taken
    /// whole: `&mut [u8]`'s and a cursor's of a slice. The buffers are not moved.
    static func eachWrittenWhole(
        _ buffers: MutSlice<ArraySlice<UInt8>>,
        _ write: (ArraySlice<UInt8>) throws(Panic) -> RustResult<Swift.UInt, IoError>
    ) throws(Panic) -> RustResult<(), IoError> {
        for index in 0..<buffers.count {
            let buffer = buffers[index]
            switch try write(buffer) {
            case .err(let error): return .err(error)
            case .ok(let count) where count < Swift.UInt(buffer.count): return .err(IoError.writeAllEof)
            case .ok: continue
            }
        }
        return .ok(())
    }
}

extension IoWriteWitness {
    /// `write_vectored`'s default: the first buffer that holds a byte written by `write`.
    public static func writeVectored(_ writer: MutRef<Value>, _ buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        try write(writer, buffers.first { value in !value.isEmpty } ?? [])
    }

    public static func isWriteVectored(_ writer: Value) -> Swift.Bool { false }

    /// `write_all_vectored`'s default: the buffers moved past what each `write_vectored` took,
    /// written until none is left, an `Interrupted` error tried again and a write that takes
    /// nothing failing with `WriteZero`. The run handed in is the caller's, whose buffers it moves.
    public static func writeAllVectored(_ writer: MutRef<Value>, _ buffers: MutSlice<ArraySlice<UInt8>>) throws(Panic)
        -> RustResult<(), IoError>
    {
        var rest = buffers
        let place = MutRef(get: { rest }, set: { value in rest = value })
        try IoSlices.advanceSlices(place, 0)
        while rest.count > 0 {
            switch try writeVectored(writer, rest.shared) {
            case .ok(0): return .err(IoError.writeAllEof)
            case .ok(let count): try IoSlices.advanceSlices(place, count)
            case .err(let error):
                if IoError.kind(error) == "Interrupted" { continue }
                return .err(error)
            }
        }
        return .ok(())
    }
}

extension IoReadWitness {
    /// `read_vectored`'s default: `read` into the first buffer that holds a byte.
    public static func readVectored(_ reader: MutRef<Value>, _ buffers: MutSlice<MutSlice<UInt8>>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        let held = (0..<buffers.count).map { value in buffers[value] }.first { value in value.count > 0 }
        return try read(reader, held ?? MutSlice(array: MutRef(get: { [] }, set: { _ in })))
    }

    public static func isReadVectored(_ reader: Value) -> Swift.Bool { false }
}
