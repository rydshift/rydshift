/// The codecs of values of several parts, over the codecs of their parts. Text is where it is
/// (`IslandLentText.swift`), its length in bytes and its UTF-8; a sequence its length and its elements; an array its elements alone,
/// since its length is its type; an `Option` or a `Result` a byte for the case, then the value.
extension IslandCodecs {
    /// `&str`, lent with the storage it is in (`IslandLentText.swift`).
    public static var text: IslandCodec<Str> {
        IslandCodec(
            encode: { (value: Str, writer: inout IslandWriter) throws(Panic) in
                try writer.lentText(value)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Str in
                try reader.lentText()
            })
    }

    /// `String`.
    public static var string: IslandCodec<RustString> {
        IslandCodec(
            encode: { (value: RustString, writer: inout IslandWriter) throws(Panic) in
                // One behind a shared reference is read where its buffer is.
                try writer.lentText(Str(bytes: value.bytes[...]))
                guard let cap = value.cap else {
                    fatalError("rydshift: a string whose buffer capacity is unknown cannot cross an island")
                }
                writer.number(UInt64(cap))
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RustString in
                let (text, at) = try reader.ownText()
                let cap = try reader.number(UInt64.self)
                guard let capacity = Swift.UInt(exactly: cap), capacity >= text.count else {
                    fatalError("rydshift: the island's answer has an invalid string capacity")
                }
                // A buffer of the island's own lies where it has it, with room for its capacity.
                let bytes = at.map { (at: Swift.UInt) in
                    IslandLentTextPlaces.bytes(text, at: at, capacity: capacity)
                } ?? text
                return RustString(bytes: bytes, cap: capacity)
            },
            // A run of its bytes, which a change writes back into it.
            parts: IslandParts(range: { (place: IslandPlace, start: Swift.Int, count: Swift.Int) -> Any? in
                let text = place.held(RustString.self)
                let bytes = start..<(start + count)
                return MutRef(
                    get: { Str(bytes: text.bytes[bytes]) },
                    set: { (left: Str) in text.bytes.replaceSubrange(bytes, with: left.bytes) })
            }))
    }

    /// The bytes of a text in the island's answer, which are UTF-8 as Rust's `str::from_utf8`
    /// reads it, or a fault of the answer.
    static func utf8(_ reader: inout IslandReader) throws(Panic) -> [UInt8] {
        let length = try reader.length()
        let bytes = Array(try reader.take(length))
        if Str.utf8Error(bytes[...]) != nil {
            fatalError("rydshift: the island's answer holds text that is not UTF-8")
        }
        return bytes
    }

    /// `Vec<T>`: its elements, then its capacity and its element's size and alignment, both ways.
    public static func vec<Element>(_ element: IslandCodec<Element>) -> IslandCodec<Vec<Element>> {
        IslandCodec(
            encode: { (value: Vec<Element>, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.run(value.elements[...], element, &writer)
                guard let layout = value.growth.element, let cap = value.cap else {
                    fatalError("rydshift: a vector whose buffer capacity is unknown cannot cross an island")
                }
                let capacity = layout.isZeroSized ? Swift.UInt.max : cap
                writer.number(UInt64(capacity))
                writer.number(UInt64(layout.size))
                writer.number(UInt64(layout.align))
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Vec<Element> in
                let (length, placement) = try reader.runLength()
                let elements = try IslandCodecs.repeated(element, length, &reader)
                let rawCap = try reader.number(UInt64.self)
                let rawSize = try reader.number(UInt64.self)
                let rawAlign = try reader.number(UInt64.self)
                guard let cap = Swift.UInt(exactly: rawCap), cap >= Swift.UInt(length),
                      let size = Swift.Int(exactly: rawSize), let align = Swift.Int(exactly: rawAlign),
                      size >= 0, align > 0
                else { fatalError("rydshift: the island's answer has an invalid vector capacity or layout") }
                let growth = VecGrowth(size: size, align: align)
                let vector = Vec(elements: elements, growth: growth, cap: cap)
                switch placement {
                case .nowhere: break
                // A buffer of the island's own it hands a program that reads addresses lies there.
                case .island(let at, let row): vector.lies(atIsland: at, row, cap: cap)
                case .program: fatalError("rydshift: the island's answer places a vector it owns in what the call lent")
                }
                return vector
            },
            parts: IslandParts.elements(element, Vec<Element>.self) { MutSlice(vector: $0) })
    }

    /// `&[T]`, which an export lends the function it calls, and which an answer may borrow.
    public static func slice<Element>(_ element: IslandCodec<Element>) -> IslandCodec<ArraySlice<Element>> {
        IslandCodec(
            encode: { (value: ArraySlice<Element>, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.run(value, element, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> ArraySlice<Element> in
                let (length, placement) = try reader.runLength()
                let elements = try IslandCodecs.repeated(element, length, &reader)
                switch placement {
                // What it is of what the call lent is the program's own.
                case .program(let allocation, let first):
                    if let first = Swift.Int(exactly: first),
                        let found: ArraySlice<Element> = reader.lentTexts.found(allocation, run: first, length)
                    {
                        return found
                    }
                    return ArraySlice(elements)
                // One of the island's own it lends a program that reads addresses lies where it says.
                case .island(let at, let row): return IslandLentRunPlaces.run(elements, at: at, row)
                case .nowhere: return ArraySlice(elements)
                }
            },
            // A slice lent to change is where its elements are.
            parts: IslandParts.elements(element, MutSlice<Element>.self) { $0 })
    }

    /// `[T; length]`.
    public static func array<Element>(_ element: IslandCodec<Element>, length: Swift.Int) -> IslandCodec<[Element]> {
        IslandCodec(
            encode: { (value: [Element], writer: inout IslandWriter) throws(Panic) in
                guard value.count == length else {
                    fatalError("rydshift: an array of \(value.count) elements crosses where one of \(length) does")
                }
                for item in value {
                    try element.encode(item, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> [Element] in
                try IslandCodecs.repeated(element, length, &reader)
            },
            parts: IslandParts.array(element))
    }

    /// The length of `elements`, with where they are where the call places them, then each of them.
    static func run<Element>(
        _ elements: ArraySlice<Element>, _ element: IslandCodec<Element>, _ writer: inout IslandWriter
    ) throws(Panic) {
        try writer.runLength(elements)
        for item in elements {
            try element.encode(item, &writer)
        }
    }

    /// The length of `elements`, then each of them.
    static func sequence<Element>(
        _ elements: ArraySlice<Element>, _ element: IslandCodec<Element>, _ writer: inout IslandWriter
    ) throws(Panic) {
        try writer.length(elements.count)
        for item in elements {
            try element.encode(item, &writer)
        }
    }

    /// `count` elements read one after another.
    static func repeated<Element>(
        _ element: IslandCodec<Element>, _ count: Swift.Int, _ reader: inout IslandReader
    ) throws(Panic) -> [Element] {
        guard count >= 0 else {
            fatalError("rydshift: an array of \(count) elements cannot cross to an island")
        }
        var elements: [Element] = []
        // The count is what the bytes say, and is not trusted with an allocation: no more is set
        // aside ahead than the bytes left could hold if an element were one byte.
        elements.reserveCapacity(min(count, reader.bytes.count - reader.at))
        for _ in 0..<count {
            elements.append(try element.decode(&reader))
        }
        return elements
    }

    public static func option<Payload>(_ payload: IslandCodec<Payload>) -> IslandCodec<Payload?> {
        IslandCodec(
            encode: { (value: Payload?, writer: inout IslandWriter) throws(Panic) in
                guard let held = value else {
                    writer.number(UInt8(0))
                    return
                }
                writer.number(UInt8(1))
                try payload.encode(held, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Payload? in
                guard try reader.tag(of: "an Option") else { return .none }
                return .some(try payload.decode(&reader))
            },
            parts: IslandParts.fields { (place: IslandPlace, _: Swift.Int) -> IslandPlace? in
                guard place.held(Payload?.self) != nil else { return nil }
                return IslandParts.field(
                    place, payload, variant: 1,
                    get: { (option: Payload?) -> Payload in
                        guard let held = option else { fatalError("rydshift: an option the island's place names holds nothing") }
                        return held
                    },
                    set: { (_: Payload?, left: Payload) -> Payload? in .some(left) })
            })
    }

    /// `task::Poll<T>`, in the order of its variants: what is ready, then that it is pending.
    public static func poll<Held>(_ held: IslandCodec<Held>) -> IslandCodec<Poll<Held>> {
        IslandCodec(
            encode: { (value: Poll<Held>, writer: inout IslandWriter) throws(Panic) in
                switch value {
                case .ready(let ready):
                    writer.variant(0)
                    try held.encode(ready, &writer)
                case .pending:
                    writer.variant(1)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Poll<Held> in
                switch try reader.variant() {
                case 0: return .ready(try held.decode(&reader))
                case 1: return .pending
                case let variant:
                    fatalError("rydshift: the variant \(variant) of the island's answer names no case of a Poll")
                }
            })
    }

    public static func result<Held, Failure>(
        _ ok: IslandCodec<Held>, _ err: IslandCodec<Failure>
    ) -> IslandCodec<RustResult<Held, Failure>> {
        IslandCodec(
            encode: { (value: RustResult<Held, Failure>, writer: inout IslandWriter) throws(Panic) in
                switch value {
                case .ok(let held):
                    writer.number(UInt8(0))
                    try ok.encode(held, &writer)
                case .err(let failure):
                    writer.number(UInt8(1))
                    try err.encode(failure, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> RustResult<Held, Failure> in
                guard try reader.tag(of: "a Result") else { return .ok(try ok.decode(&reader)) }
                return .err(try err.decode(&reader))
            },
            parts: IslandParts.fields { (place: IslandPlace, _: Swift.Int) -> IslandPlace? in
                switch place.held(RustResult<Held, Failure>.self) {
                case .ok:
                    return IslandParts.field(
                        place, ok,
                        get: { (outcome: RustResult<Held, Failure>) -> Held in
                            guard case .ok(let held) = outcome else { fatalError("rydshift: a result the island's place names changed side") }
                            return held
                        },
                        set: { (_: RustResult<Held, Failure>, left: Held) -> RustResult<Held, Failure> in .ok(left) })
                case .err:
                    return IslandParts.field(
                        place, err, variant: 1,
                        get: { (outcome: RustResult<Held, Failure>) -> Failure in
                            guard case .err(let failure) = outcome else { fatalError("rydshift: a result the island's place names changed side") }
                            return failure
                        },
                        set: { (_: RustResult<Held, Failure>, left: Failure) -> RustResult<Held, Failure> in .err(left) })
                }
            })
    }

    /// `Cow<B>`: which it is, borrowed or owned, then what it borrows or owns. An island only
    /// gives one back.
    public static func cow<Borrowed, Owned>(
        _ borrowed: IslandCodec<Borrowed>, _ owned: IslandCodec<Owned>
    ) -> IslandCodec<Cow<Borrowed, Owned>> {
        IslandCodec(
            encode: { (value: Cow<Borrowed, Owned>, writer: inout IslandWriter) throws(Panic) in
                switch value {
                case .Borrowed(let held):
                    writer.variant(0)
                    try borrowed.encode(held, &writer)
                case .Owned(let held):
                    writer.variant(1)
                    try owned.encode(held, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Cow<Borrowed, Owned> in
                switch try reader.variant() {
                case 0: return .Borrowed(try borrowed.decode(&reader))
                case 1: return .Owned(try owned.decode(&reader))
                case let variant:
                    fatalError("rydshift: the variant \(variant) of the island's answer names no case of a Cow")
                }
            })
    }

    /// `Box<T>`, which crosses as what it holds.
    public static func box<Inner>(_ inner: IslandCodec<Inner>) -> IslandCodec<Box<Inner>> {
        IslandCodec(
            encode: { (value: Box<Inner>, writer: inout IslandWriter) throws(Panic) in
                try inner.encode(value.value, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Box<Inner> in
                IslandCodecs.boxed(try inner.decode(&reader))
            },
            // A box is no part of its own: what it holds is where it is.
            parts: IslandParts(through: { (place: IslandPlace) -> IslandPlace in
                let boxed = place.held(Box<Inner>.self)
                return IslandPlace(
                    read: { boxed.value },
                    write: { (left: Any) in if let left = left as? Inner { boxed.value = left } },
                    parts: inner.parts)
            }, boxed: { (place: IslandPlace) -> PlaceAddress? in
                RawPointers.placeAddress(ofBox: place.held(Box<Inner>.self))
            }))
    }

    /// A tuple of one field, which Swift holds as the runtime's `Tuple1`.
    public static func tuple1<Field>(_ field: IslandCodec<Field>) -> IslandCodec<Tuple1<Field>> {
        IslandCodec(
            encode: { (value: Tuple1<Field>, writer: inout IslandWriter) throws(Panic) in
                try field.encode(value._0, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Tuple1<Field> in
                Tuple1(try field.decode(&reader))
            },
            parts: IslandParts.fields { (place: IslandPlace, index: Swift.Int) -> IslandPlace? in
                guard index == 0 else { return nil }
                return IslandParts.field(
                    place, field, get: { (tuple: Tuple1<Field>) -> Field in tuple._0 },
                    set: { (_: Tuple1<Field>, left: Field) -> Tuple1<Field> in Tuple1(left) })
            })
    }

    /// A tuple of two fields or more, its fields in order.
    public static func tuple<each Part>(_ part: repeat IslandCodec<each Part>) -> IslandCodec<(repeat each Part)> {
        let parts = (repeat each part)
        return IslandCodec(
            encode: { (value: (repeat each Part), writer: inout IslandWriter) throws(Panic) in
                for (field, codec) in repeat (each value, each parts) {
                    try codec.encode(field, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> (repeat each Part) in
                (repeat try (each parts).decode(&reader))
            },
            parts: IslandParts.fields { (place: IslandPlace, index: Swift.Int) -> IslandPlace? in
                var position = 0
                var found: IslandParts?? = nil
                for codec in repeat each parts {
                    if position == index { found = .some(codec.parts) }
                    position += 1
                }
                guard let fieldParts = found else { return nil }
                return IslandPlace(
                    read: { () -> Any in
                        let held: (repeat each Part) = place.held((repeat each Part).self)
                        return IslandCodecs.field(index, repeat each held)
                    },
                    write: { (left: Any) in
                        let held: (repeat each Part) = place.held((repeat each Part).self)
                        let replaced: (repeat each Part) = IslandCodecs.replacing(index, left, repeat each held)
                        place.put(replaced)
                    },
                    parts: fieldParts)
            })
    }

    /// The field at `index` of the tuple of `fields`.
    static func field<each Part>(_ index: Swift.Int, _ fields: repeat each Part) -> Any {
        var position = 0
        for element in repeat each fields {
            if position == index { return element }
            position += 1
        }
        fatalError("rydshift: the island's place names field \(index) of a tuple of \(position)")
    }

    /// The tuple of `fields` with its field at `index` made `value`.
    static func replacing<each Part>(_ index: Swift.Int, _ value: Any, _ fields: repeat each Part) -> (repeat each Part) {
        var position = -1
        func kept<Field>(_ element: Field) -> Field {
            position += 1
            guard position == index, let replaced = value as? Field else { return element }
            return replaced
        }
        return (repeat kept(each fields))
    }

    /// `process::ExitCode`: the status `to_i32` reads, which an island's target holds as a byte.
    public static var exitCode: IslandCodec<ExitCode> {
        IslandCodec(
            encode: { (value: ExitCode, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.i32.encode(Int32(value.code), &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> ExitCode in
                let status = try IslandCodecs.i32.decode(&reader)
                guard let code = UInt8(exactly: status) else {
                    fatalError("rydshift: the island's answer has the status \(status), which no exit code has")
                }
                return ExitCode(code: code)
            })
    }

    /// `cmp::Ordering`: the number of its variant, in the order Rust declares them.
    public static var ordering: IslandCodec<Ordering> {
        IslandCodec(
            encode: { (value: Ordering, writer: inout IslandWriter) throws(Panic) in
                switch value {
                case .Less: writer.variant(0)
                case .Equal: writer.variant(1)
                case .Greater: writer.variant(2)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Ordering in
                switch try reader.variant() {
                case 0: return .Less
                case 1: return .Equal
                case 2: return .Greater
                case let variant:
                    fatalError("rydshift: the variant \(variant) of the island's answer names no case of an Ordering")
                }
            })
    }
}
