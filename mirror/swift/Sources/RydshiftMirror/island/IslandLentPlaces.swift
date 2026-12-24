/// A mutable reference an island function gives back into what the call lent it to change. The
/// island says where it is (`rydshift_island/src/wire/located.rs`): the parameter, which of the
/// places that parameter lends to change, in the order they were written, and the path of parts
/// down to it, each by its position among the parts of what holds it in the order they cross; a
/// slice or text by the part that holds it and the range of it. The program finds that place in
/// its own value once what the island left is read back into it.
public struct IslandPlace {
    let read: () -> Any
    let write: (Any) -> Void
    let parts: IslandParts?
    /// The variant of what holds it that it is a field of, by its position among them: the only
    /// one of a struct's or a tuple's.
    let variant: Swift.Int

    public init(read: @escaping () -> Any, write: @escaping (Any) -> Void, parts: IslandParts?, variant: Swift.Int = 0) {
        self.read = read
        self.write = write
        self.parts = parts
        self.variant = variant
    }

    /// What is there, of the type the place holds.
    public func held<Held>(_ type: Held.Type) -> Held {
        guard let held = read() as? Held else {
            fatalError("rydshift: the island gave back a mutable reference into a place that holds a \(Swift.type(of: read()))")
        }
        return held
    }

    /// Puts `value`, of the type the place holds, there.
    func put<Held>(_ value: Held) {
        write(value)
    }
}

/// How the parts of the values a codec crosses are found: the place of the part at a position, a
/// run of the elements, and what the value is no more than, as a box is its value.
public struct IslandParts {
    let part: ((IslandPlace, Swift.Int) -> IslandPlace?)?
    let range: ((IslandPlace, Swift.Int, Swift.Int) -> Any?)?
    let through: ((IslandPlace) -> IslandPlace)?
    /// Where the part at a position lies, of a value whose parts lie apart from it, laid out so.
    let element: ((IslandPlace, Swift.Int, IslandLentRow) -> PlaceAddress?)?
    /// Where what a box holds lies.
    let boxed: ((IslandPlace) -> PlaceAddress?)?

    public init(
        part: ((IslandPlace, Swift.Int) -> IslandPlace?)? = nil,
        range: ((IslandPlace, Swift.Int, Swift.Int) -> Any?)? = nil,
        through: ((IslandPlace) -> IslandPlace)? = nil,
        element: ((IslandPlace, Swift.Int, IslandLentRow) -> PlaceAddress?)? = nil,
        boxed: ((IslandPlace) -> PlaceAddress?)? = nil
    ) {
        self.part = part
        self.range = range
        self.through = through
        self.element = element
        self.boxed = boxed
    }

    /// The parts of a struct's, a tuple's or an enum's value: the place of each field, by its
    /// position among those of the value's variant.
    public static func fields(_ part: @escaping (IslandPlace, Swift.Int) -> IslandPlace?) -> IslandParts {
        IslandParts(part: part)
    }

    /// The place of a field of the value at `place`, of its `variant`, which `get` reads and `set`
    /// makes a value of with the field changed.
    public static func field<Record, Field>(
        _ place: IslandPlace, _ codec: IslandCodec<Field>, variant: Swift.Int = 0,
        get: @escaping (Record) -> Field, set: @escaping (Record, Field) -> Record
    ) -> IslandPlace {
        IslandPlace(
            read: { get(place.held(Record.self)) },
            write: { (left: Any) in
                guard let field = left as? Field else { fatalError("rydshift: a field of the island's place took a \(Swift.type(of: left))") }
                place.put(set(place.held(Record.self), field))
            },
            parts: codec.parts, variant: variant)
    }
}

extension IslandCodec {
    /// This codec, finding the parts of what it crosses as `parts` says.
    public func parted(_ parts: IslandParts) -> IslandCodec<Value> {
        IslandCodec(encode: encoding, decode: decoding, parts: parts)
    }
}

extension IslandWriter {
    /// Records the place of a parameter that is a mutable reference, after what is inside it.
    public mutating func lent<Held>(_ place: MutRef<Held>, _ codec: IslandCodec<Held>) {
        record(IslandPlace(read: { place.value }, write: { (left: Any) in if let left = left as? Held { place.value = left } }, parts: codec.parts))
    }

    /// Records a parameter that is the object it refers to, which takes what is written in place.
    public mutating func lent<Held: AnyObject>(object: Held, _ codec: IslandCodec<Held>, _ replace: @escaping (Held, Held) -> Void) {
        record(IslandPlace(
            read: { object },
            write: { (left: Any) in if let left = left as? Held, left !== object { replace(object, left) } },
            parts: codec.parts))
    }

    /// Records a parameter that is a mutable slice, whose elements are changed where they are.
    public mutating func lent<Element>(slice: MutSlice<Element>, _ element: IslandCodec<Element>) {
        record(IslandPlace(read: { slice }, write: { _ in }, parts: IslandParts.elements(element, MutSlice<Element>.self) { $0 }))
    }
}

extension IslandParts {
    /// The parts of what holds elements in a run, as the slice `run` makes of it: each element,
    /// and a run of them.
    static func elements<Holder, Element>(
        _ element: IslandCodec<Element>, _ holder: Holder.Type, _ run: @escaping (Holder) -> MutSlice<Element>
    ) -> IslandParts {
        IslandParts(
            part: { (place: IslandPlace, index: Swift.Int) -> IslandPlace? in
                let slice = run(place.held(Holder.self))
                guard index < slice.count else { return nil }
                return IslandPlace(
                    read: { slice[index] },
                    write: { (left: Any) in if let left = left as? Element { slice[index] = left } },
                    parts: element.parts)
            },
            range: { (place: IslandPlace, start: Swift.Int, count: Swift.Int) -> Any? in
                run(place.held(Holder.self)).window(start..<(start + count))
            },
            element: { (place: IslandPlace, index: Swift.Int, laid: IslandLentRow) -> PlaceAddress? in
                guard case .row(let row) = laid else { return nil }
                let slice = run(place.held(Holder.self))
                return slice.elementPlace(slice.start + index, row)
            })
    }

    /// The place `reference` names, of a value `codec` crosses.
    static func referred<Held>(_ reference: MutRef<Held>, _ codec: IslandCodec<Held>) -> IslandPlace {
        IslandPlace(
            read: { reference.value },
            write: { (left: Any) in if let left = left as? Held { reference.value = left } },
            parts: codec.parts)
    }

    /// The parts of a collection, each the place the `index`th of what `places` lists is, or of
    /// what `keys` do, which nothing is lent to change; `lying` says where one lies.
    static func listed<Collection, Held, Key>(
        _ collection: Collection.Type, _ codec: IslandCodec<Held>,
        _ places: @escaping (Collection, Swift.Int) -> MutRef<Held>?,
        keys: (codec: IslandCodec<Key>, places: (Collection, Swift.Int) -> Key?),
        lying: @escaping (Collection, Swift.Int, IslandLentRow) -> PlaceAddress?
    ) -> IslandParts {
        IslandParts(
            part: { (place: IslandPlace, index: Swift.Int) -> IslandPlace? in
                let held = place.held(Collection.self)
                if let found = places(held, index) { return referred(found, codec) }
                guard let key = keys.places(held, index) else { return nil }
                return IslandPlace(read: { key }, write: { _ in }, parts: keys.codec.parts)
            },
            element: { (place: IslandPlace, index: Swift.Int, row: IslandLentRow) -> PlaceAddress? in
                lying(place.held(Collection.self), index, row)
            })
    }

    /// The parts of a collection of one type of elements.
    static func listed<Collection, Held>(
        _ collection: Collection.Type, _ codec: IslandCodec<Held>,
        _ places: @escaping (Collection, Swift.Int) -> MutRef<Held>?,
        lying: @escaping (Collection, Swift.Int, IslandLentRow) -> PlaceAddress?
    ) -> IslandParts {
        listed(collection, codec, places, keys: (codec, { _, _ in nil }), lying: lying)
    }

    /// The parts of an array, whose place is the array's own.
    static func array<Element>(_ element: IslandCodec<Element>) -> IslandParts {
        let slice = { (place: IslandPlace) -> MutSlice<Element> in
            MutSlice(array: MutRef(get: { place.held([Element].self) }, set: { (left: [Element]) in place.put(left) }))
        }
        return IslandParts(
            part: { (place: IslandPlace, index: Swift.Int) -> IslandPlace? in
                IslandParts.elements(element, MutSlice<Element>.self) { $0 }.part?(
                    IslandPlace(read: { slice(place) }, write: { _ in }, parts: nil), index)
            },
            range: { (place: IslandPlace, start: Swift.Int, count: Swift.Int) -> Any? in
                slice(place).window(start..<(start + count))
            })
    }
}

extension IslandCodecs {
    /// The answer that is a mutable reference into what the call lent to change, as the `MutRef`
    /// the program holds it by.
    public static func placed<Held>(_ lent: [[IslandPlace]]) -> IslandCodec<MutRef<Held>> {
        placedAnswer(lent, empty: { fatalError("rydshift: the island gave back an empty reference to a sized value") }) { (found: Any) -> MutRef<Held>? in
            if let made = found as? MutRef<Held> { return made }
            guard let place = found as? IslandPlace, place.read() is Held else { return nil }
            return MutRef(get: { place.held(Held.self) }, set: { (left: Held) in place.put(left) })
        }
    }

    /// The answer that is a mutable reference to text, a run of the bytes of one place.
    public static func placed(text lent: [[IslandPlace]]) -> IslandCodec<MutRef<Str>> {
        placedAnswer(lent, empty: { MutRef(holding: Str(bytes: [][...])) }) { (found: Any) -> MutRef<Str>? in
            found as? MutRef<Str>
        }
    }

    /// The answer that is a mutable reference to an object of the runtime's, the object itself.
    public static func placed<Held: AnyObject>(object lent: [[IslandPlace]]) -> IslandCodec<Held> {
        placedAnswer(lent, empty: { fatalError("rydshift: the island gave back an empty reference to an object") }) { (found: Any) -> Held? in
            (found as? IslandPlace)?.read() as? Held
        }
    }

    /// The answer that is a mutable slice, a run of the elements of one place.
    public static func placed<Element>(slice lent: [[IslandPlace]]) -> IslandCodec<MutSlice<Element>> {
        placedAnswer(lent, empty: { MutSlice(array: MutRef(holding: [])) }) { (found: Any) -> MutSlice<Element>? in
            found as? MutSlice<Element>
        }
    }

    /// Where the answer refers, found in `lent` and made what the program holds by `made`.
    static func placedAnswer<Answer>(
        _ lent: [[IslandPlace]], empty: @escaping () -> Answer, _ made: @escaping (Any) -> Answer?
    ) -> IslandCodec<Answer> {
        IslandCodec(
            encode: { (_: Answer, _: inout IslandWriter) throws(Panic) in
                fatalError("rydshift: a mutable reference given back is never written to an island")
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Answer in
                switch try reader.number(UInt8.self) {
                case 0: return empty()
                case 1: break
                default: fatalError("rydshift: the island gave back a mutable reference to what it was not lent, which the program cannot reach")
                }
                let parameter = Swift.Int(try reader.number(UInt32.self))
                let index = Swift.Int(try reader.number(UInt32.self))
                guard parameter < lent.count, index < lent[parameter].count else {
                    fatalError("rydshift: the island gave back a mutable reference into what the call did not lend")
                }
                var current = lent[parameter][index]
                let steps = try reader.length()
                for _ in 0..<steps {
                    let position = Swift.Int(try reader.number(UInt32.self))
                    current = through(current)
                    guard let part = current.parts?.part?(current, position) else {
                        fatalError("rydshift: the island gave back a mutable reference into a part the program's value has not")
                    }
                    current = part
                }
                if try reader.tag(of: "an Option") {
                    let start = Swift.Int(try reader.number(UInt64.self))
                    let count = Swift.Int(try reader.number(UInt64.self))
                    let ranged = through(current)
                    guard let range = ranged.parts?.range?(ranged, start, count), let answer = made(range) else {
                        fatalError("rydshift: the island gave back a mutable reference into a run of what has none")
                    }
                    return answer
                }
                // A box is the value it holds, which the reference may be to.
                while true {
                    if let answer = made(current) { return answer }
                    guard let inner = current.parts?.through?(current) else {
                        fatalError("rydshift: the island gave back a mutable reference to a place of another type")
                    }
                    current = inner
                }
            })
    }

    /// What `place` is no more than, as a box is its value, down to what has parts of its own.
    static func through(_ place: IslandPlace) -> IslandPlace {
        var current = place
        while current.parts?.part == nil && current.parts?.range == nil, let inner = current.parts?.through?(current) {
            current = inner
        }
        return current
    }
}
