// What generic code that holds what an io adapter wraps otherwise is handed or gives back: the
// adapter made again around it crossed, its state kept. One that reaches what it wraps through
// the closures it was made with reaches it as this side holds it, through the crossing each way,
// so what an operation changes is held as this side holds it. A view of a writer lent mutably
// shares its buffer and writes through the original's own.

/// `place`, of one side's value, as the place of the other side's: read through `back` and
/// written through `toward`.
func crossedPlace<Held, Other>(
    _ place: MutRef<Other>, _ back: @escaping (Other) -> Held, _ toward: @escaping (Held) -> Other
) -> MutRef<Held> {
    MutRef(get: { back(place.value) }, set: { (written: Held) in place.value = toward(written) })
}

extension Cursor {
    public func crossed<Crossed, Failure: Swift.Error>(
        _ each: (Element) throws(Failure) -> Crossed
    ) throws(Failure) -> Cursor<Crossed> {
        Cursor<Crossed>(try each(inner), pos: pos)
    }
}

extension IoTake {
    public func crossed<Crossed, Failure: Swift.Error>(
        _ each: (Element) throws(Failure) -> Crossed
    ) throws(Failure) -> IoTake<Crossed> {
        IoTake<Crossed>(try each(inner), len: len, limit: limit)
    }
}

extension IoChain {
    public func crossed<First, Second, Failure: Swift.Error>(
        _ first: (Element) throws(Failure) -> First, _ second: (Output) throws(Failure) -> Second
    ) throws(Failure) -> IoChain<First, Second> {
        IoChain<First, Second>(try first(self.first), try second(self.second), doneFirst: doneFirst)
    }
}

extension BufReader {
    public func crossed<Crossed, Failure: Swift.Error>(
        _ each: (Reader) throws(Failure) -> Crossed
    ) throws(Failure) -> BufReader<Crossed> {
        BufReader<Crossed>(try each(inner), buf, pos: pos, filled: filled, initialized: initialized)
    }
}

extension BufWriter {
    /// The writer moved to the other side, which holds what it wraps as `toward` makes it.
    public func crossed<Other>(
        _ toward: @escaping (Writer) -> Other, _ back: @escaping (Other) -> Writer
    ) -> BufWriter<Other> {
        BufWriter<Other>(
            inner: toward(inner), buf: buf, panicked: panicked,
            write: { (place: MutRef<Other>, bytes: ArraySlice<UInt8>) throws(Panic) in
                try self.writeInner(crossedPlace(place, back, toward), bytes)
            },
            writeAll: { (place: MutRef<Other>, bytes: ArraySlice<UInt8>) throws(Panic) in
                try self.writeAllInner(crossedPlace(place, back, toward), bytes)
            },
            flush: { (place: MutRef<Other>) throws(Panic) in
                try self.flushInner(crossedPlace(place, back, toward))
            },
            writeVectored: { (place: MutRef<Other>, buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic) in
                try self.writeVectoredInner(crossedPlace(place, back, toward), buffers)
            },
            isWriteVectored: { (held: Other) in self.isWriteVectoredInner(back(held)) })
    }

    /// A view of the writer lent mutably to the other side: it shares the buffer and writes
    /// through this writer's own of what it wraps, which it reads as `toward` makes it.
    public func viewed<Other>(_ toward: @escaping (Writer) -> Other) -> BufWriter<Other> {
        BufWriter<Other>(
            inner: toward(inner), buf: buf, panicked: panicked,
            write: { (_: MutRef<Other>, bytes: ArraySlice<UInt8>) throws(Panic) in
                try self.writeInner(self.innerPlace, bytes)
            },
            writeAll: { (_: MutRef<Other>, bytes: ArraySlice<UInt8>) throws(Panic) in
                try self.writeAllInner(self.innerPlace, bytes)
            },
            flush: { (_: MutRef<Other>) throws(Panic) in try self.flushInner(self.innerPlace) },
            writeVectored: { (_: MutRef<Other>, buffers: ArraySlice<ArraySlice<UInt8>>) throws(Panic) in
                try self.writeVectoredInner(self.innerPlace, buffers)
            },
            isWriteVectored: { (_: Other) in self.isWriteVectoredInner(self.inner) })
    }
}

extension LineWriter {
    public func crossed<Other>(
        _ toward: @escaping (Writer) -> Other, _ back: @escaping (Other) -> Writer
    ) -> LineWriter<Other> {
        LineWriter<Other>(inner.crossed(toward, back))
    }

    public func viewed<Other>(_ toward: @escaping (Writer) -> Other) -> LineWriter<Other> {
        LineWriter<Other>(inner.viewed(toward))
    }
}

extension IoBytes {
    public func crossed<Other>(
        _ toward: @escaping (Reader) -> Other, _ back: @escaping (Other) -> Reader
    ) -> IoBytes<Other> {
        IoBytes<Other>(
            reader: toward(reader),
            dropReader: dropReader.map { (dropping: @escaping (Reader) throws(Panic) -> Void) in
                crossedDrop(dropping, back)
            },
            read: { (place: MutRef<Other>, buf: MutSlice<UInt8>) throws(Panic) in
                try self.read(crossedPlace(place, back, toward), buf)
            },
            hint: { (held: Other) in self.hint(back(held)) })
    }
}

extension IoLines {
    public func crossed<Other>(
        _ toward: @escaping (Reader) -> Other, _ back: @escaping (Other) -> Reader
    ) -> IoLines<Other> {
        IoLines<Other>(
            reader: toward(reader),
            dropReader: dropReader.map { (dropping: @escaping (Reader) throws(Panic) -> Void) in
                crossedDrop(dropping, back)
            },
            readLine: { (place: MutRef<Other>, line: RustString) throws(Panic) in
                try self.readLine(crossedPlace(place, back, toward), line)
            })
    }
}

extension IoSplit {
    public func crossed<Other>(
        _ toward: @escaping (Reader) -> Other, _ back: @escaping (Other) -> Reader
    ) -> IoSplit<Other> {
        IoSplit<Other>(
            reader: toward(reader),
            dropReader: dropReader.map { (dropping: @escaping (Reader) throws(Panic) -> Void) in
                crossedDrop(dropping, back)
            },
            delimiter: delimiter,
            readUntil: { (place: MutRef<Other>, byte: UInt8, run: Vec<UInt8>) throws(Panic) in
                try self.readUntil(crossedPlace(place, back, toward), byte, run)
            })
    }
}

/// What drops the other side's reader as this side's `dropping` drops it, read through `back`.
func crossedDrop<Held, Other>(
    _ dropping: @escaping (Held) throws(Panic) -> Void, _ back: @escaping (Other) -> Held
) -> (Other) throws(Panic) -> Void {
    { (other: Other) throws(Panic) in try dropping(back(other)) }
}
