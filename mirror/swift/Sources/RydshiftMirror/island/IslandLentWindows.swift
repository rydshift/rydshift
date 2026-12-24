/// A shared run the program holds where it lies, as a `MutSlice`, inside a value that crosses: a
/// field or a cell's value. It crosses as any run does, with the array storage it is in, and what
/// the island gives back of that storage, in that call or a later one, is the program's own window
/// of it, which lies where the program's run does. What holds each window lent is kept by where its
/// storage lies in Swift: an object weakly, so a window is found only while its storage lives, and
/// the place of an array or a slice as it is, once for each run lent.
final class IslandLentWindows: @unchecked Sendable {
    // Shared across threads safely: `lent` and `sweepAt` are read and written under `monitor`.
    static let shared = IslandLentWindows()
    private let monitor = Monitor()
    private var lent: [UInt64: [Entry]] = [:]
    /// How many allocations the table may hold before the stale ones are let go of.
    private var sweepAt = 64

    /// What holds a window and the window made again of it, `first` the index of its first element
    /// in that storage as Swift has it.
    private struct Entry {
        weak var object: AnyObject?
        let place: Any?
        let first: Swift.Int
        let count: Swift.Int
        let window: (Any) -> Any?

        var holder: Any? { object ?? place }
    }

    /// Notes that `window`, whose elements are at `first` of `allocation`, was lent.
    static func lent<Element>(_ window: MutSlice<Element>, _ allocation: UInt64, first: Swift.Int) {
        let (holder, made) = window.madeAgain
        let entry = switch holder {
        case .object(let object): Entry(object: object, place: nil, first: first, count: window.count, window: made)
        case .place(let place): Entry(object: nil, place: place, first: first, count: window.count, window: made)
        }
        shared.monitor.locked {
            if shared.lent.count >= shared.sweepAt {
                shared.lent = shared.lent.compactMapValues { entries in
                    let live = entries.filter { entry in entry.holder != nil }
                    return live.isEmpty ? nil : live
                }
                shared.sweepAt = Swift.max(64, shared.lent.count * 2)
            }
            // The run lent again is the window the program holds now.
            var entries = shared.lent[allocation, default: []].filter { lent in
                lent.holder != nil && (lent.first != first || lent.count != window.count)
            }
            entries.append(entry)
            shared.lent[allocation] = entries
        }
    }

    /// The program's window of the `count` elements at `first` of `allocation`, within one lent.
    static func found<Element>(_ allocation: UInt64, _ first: Swift.Int, _ count: Swift.Int) -> MutSlice<Element>? {
        let entries = shared.monitor.locked { shared.lent[allocation] ?? [] }
        for entry in entries.reversed() where entry.first <= first && first + count <= entry.first + entry.count {
            guard let holder = entry.holder, let window = entry.window(holder) as? MutSlice<Element> else { continue }
            let offset = first - entry.first
            return window.window(offset..<(offset + count))
        }
        return nil
    }
}

/// What holds the elements of a window: an object, or the place of an array or a slice.
private enum WindowHolder {
    case object(AnyObject)
    case place(Any)
}

extension MutSlice {
    /// What holds the elements, and this window made again of it.
    fileprivate var madeAgain: (holder: WindowHolder, window: (Any) -> Any?) {
        let (start, count, row) = (self.start, self.count, self.row)
        switch storage {
        case .vector(let vector):
            return (.object(vector), { holder in (holder as? Vec<Subject>).map { MutSlice(.vector($0), start, count, row) } })
        case .deque(let deque, let slots):
            return (.object(deque), { holder in (holder as? VecDeque<Subject>).map { MutSlice(.deque($0, slots), start, count, row) } })
        case .boxed(let boxed):
            return (.object(boxed), { holder in (holder as? Box<ArraySlice<Subject>>).map { MutSlice(.boxed($0), start, count, row) } })
        case .array(let array):
            return (.place(array), { holder in (holder as? MutRef<[Subject]>).map { MutSlice(.array($0), start, count, row) } })
        case .slice(let slice):
            return (.place(slice), { holder in (holder as? MutRef<ArraySlice<Subject>>).map { MutSlice(.slice($0), start, count, row) } })
        }
    }
}

extension IslandCodecs {
    /// `&T` of a sized `T` the program holds where it lies, as a `MutRef`, inside a value that
    /// crosses: it crosses as the value. What comes back to a value the call lent is the program's
    /// own reference (`IslandLentValues.swift`), and one to the island's own memory lies there; any
    /// other is a reference of no place the program names, whose address is refused where it is read.
    public static func heldValue<Value>(_ value: IslandCodec<Value>, _ kind: Swift.String) -> IslandCodec<MutRef<Value>> {
        IslandCodec(
            encode: { (reference: MutRef<Value>, writer: inout IslandWriter) throws(Panic) in
                writer.lend(
                    IslandLentValue(
                        reference: reference, kind: kind, place: IslandParts.referred(reference, value),
                        lying: { reference.placeAddress }))
                try value.encode(reference.value, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> MutRef<Value> in
                let given = reader.takeGivenReference()
                let read = try value.decode(&reader)
                switch given {
                case .lent(let own, let parts):
                    // Of the references whose values were written there, the one to a value of this type.
                    if let lent = own.lazy.compactMap({ $0.reference as? MutRef<Value> }).first { return lent }
                    guard let part = parts.first(where: { $0.place.read() is Value }) else { return RawPointers.fixed(read) }
                    let reference = MutRef<Value>(get: { part.place.held(Value.self) }, set: { (left: Value) in part.place.put(left) })
                    return part.lying.map { reference.placed(at: $0) } ?? reference
                case .island(let address):
                    return RawPointers.fixed(read, at: IslandGivenReference.place(address))
                case nil:
                    return RawPointers.fixed(read)
                }
            })
    }

    /// `&[T]` the program holds where it lies, as a `MutSlice`, inside a value that crosses: what
    /// comes back of a run it lent is its own window of it.
    public static func heldSlice<Element>(_ element: IslandCodec<Element>, _ kind: Swift.String) -> IslandCodec<MutSlice<Element>> {
        IslandCodec(
            encode: { (value: MutSlice<Element>, writer: inout IslandWriter) throws(Panic) in
                writer.lend(
                    IslandLentValue(
                        reference: value, kind: kind,
                        place: IslandPlace(
                            read: { value }, write: { _ in },
                            parts: IslandParts.elements(element, MutSlice<Element>.self) { $0 }),
                        lying: { nil }))
                let shared = value.shared
                if let allocation = try writer.runLength(shared) {
                    IslandLentWindows.lent(value, allocation, first: shared.startIndex)
                }
                for item in shared {
                    try element.encode(item, &writer)
                }
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> MutSlice<Element> in
                let (length, placement) = try reader.runLength()
                let elements = try IslandCodecs.repeated(element, length, &reader)
                switch placement {
                case .program(let allocation, let first):
                    if let first = Swift.Int(exactly: first),
                        let found: MutSlice<Element> = IslandLentWindows.found(allocation, first, length)
                    {
                        return found
                    }
                    return MutSlice(slice: MutRef(holding: ArraySlice(elements)))
                // One of the island's own lies where it says.
                case .island(let at, let row):
                    return MutSlice(slice: MutRef(holding: IslandLentRunPlaces.run(elements, at: at, row)))
                case .nowhere:
                    return MutSlice(slice: MutRef(holding: ArraySlice(elements)))
                }
            },
            parts: IslandParts.elements(element, MutSlice<Element>.self) { $0 })
    }
}
