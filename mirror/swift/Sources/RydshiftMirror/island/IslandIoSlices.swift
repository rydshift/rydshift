/// Buffers of vectored io an island lends the program to read into, as `Read::read_vectored` is
/// handed them: each its own bytes, which the program's views are of. What the program wrote
/// goes back with what each element views: a buffer's bytes, or bytes of its own.
public final class LentIoSlices {
    let buffers: [Box<ArraySlice<UInt8>>]
    /// What the program is handed: a view of each buffer, which it may change.
    public let views: MutSlice<MutSlice<UInt8>>

    public init(reading reader: inout IslandReader) throws(Panic) {
        let count = try reader.length()
        var buffers: [Box<ArraySlice<UInt8>>] = []
        buffers.reserveCapacity(count)
        for _ in 0..<count {
            let length = try reader.length()
            buffers.append(Box(try reader.take(length)))
        }
        self.buffers = buffers
        views = MutSlice(boxed: Box(ArraySlice(buffers.map { buffer in MutSlice(boxed: buffer) })))
    }

    /// Writes each buffer's bytes, then where each element of the views looks.
    public func encode(_ writer: inout IslandWriter) throws(Panic) {
        for buffer in buffers {
            try writer.length(buffer.value.count)
            writer.raw(buffer.value)
        }
        try writer.length(views.count)
        for index in 0..<views.count {
            let view = views[index]
            if case .boxed(let held) = view.storage,
                let buffer = buffers.firstIndex(where: { lent in lent === held })
            {
                writer.number(UInt64(buffer))
                writer.number(UInt64(view.start))
                writer.number(UInt64(view.count))
            } else {
                writer.number(UInt64(buffers.count))
                try writer.length(view.count)
                writer.raw(view.shared)
            }
        }
    }
}
