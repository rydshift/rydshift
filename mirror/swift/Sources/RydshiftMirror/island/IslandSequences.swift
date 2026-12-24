// The codecs of the standard library's other sequences: a deque as the vector of its elements and
// where it begins in its buffer, a list as its elements, and a heap as the vector it is, in the
// order it holds its elements.

/// How the elements of a heap that crosses compare once the program holds it.
public struct IslandHeaping<Element> {
    let made: (Vec<Element>) -> BinaryHeap<Element>

    public init<Ordered: PartialOrdWitness>(_ ordered: Ordered.Type)
    where Ordered.Value == Element, Ordered.Other == Element {
        made = { (data: Vec<Element>) in BinaryHeap.made(data, ordered) }
    }

    private init() {
        let unasked = { (_: Element, _: Element, _: Location) throws(Panic) -> Swift.Bool in
            fatalError("rydshift: a heap of elements with no order compares two")
        }
        made = { (data: Vec<Element>) in BinaryHeap(data, unasked, unasked, unasked) }
    }

    /// Of elements that have no order: the heap was never given one.
    public static var unasked: IslandHeaping<Element> { IslandHeaping() }
}

extension IslandCodecs {
    /// `VecDeque<T>`: its elements, capacity and layout as a vector's, then where it begins.
    public static func vecDeque<Element>(_ element: IslandCodec<Element>) -> IslandCodec<VecDeque<Element>> {
        let vector = vec(element)
        return IslandCodec(
            encode: { (deque: VecDeque<Element>, writer: inout IslandWriter) throws(Panic) in
                try vector.encode(Vec(elements: deque.elements, growth: deque.growth, cap: deque.cap), &writer)
                let zeroSized = deque.growth.element?.isZeroSized == true
                writer.number(zeroSized ? UInt64(deque.zeroHead) : UInt64(deque.head))
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> VecDeque<Element> in
                let held = try vector.decode(&reader)
                let written = try reader.number(UInt64.self)
                let zeroSized = held.growth.element?.isZeroSized == true
                if zeroSized, let head = Swift.UInt(exactly: written) {
                    let deque = VecDeque(elements: held.elements, head: 0, growth: held.growth, cap: held.cap)
                    deque.zeroHead = head
                    return deque
                }
                guard let head = Swift.Int(exactly: written), head == 0 || Swift.UInt(head) < held.cap ?? 0 else {
                    fatalError("rydshift: a deque of the island's answer begins past its buffer, at \(written)")
                }
                return VecDeque(elements: held.elements, head: head, growth: held.growth, cap: held.cap)
            },
            // An element, and a run of them that is one slice of its ring.
            parts: IslandParts(
                part: { (place: IslandPlace, index: Swift.Int) -> IslandPlace? in
                    let deque = place.held(VecDeque<Element>.self)
                    return Swift.UInt(index) < deque.len ? IslandParts.referred(deque.place(index), element) : nil
                },
                range: { (place: IslandPlace, start: Swift.Int, count: Swift.Int) -> Any? in
                    let deque = place.held(VecDeque<Element>.self)
                    let first = deque.slot(start)
                    return MutSlice(deque: deque, first..<(first + count))
                },
                element: { (place: IslandPlace, index: Swift.Int, laid: IslandLentRow) -> PlaceAddress? in
                    let deque = place.held(VecDeque<Element>.self)
                    guard case .row(let row) = laid, Swift.UInt(index) < deque.len else { return nil }
                    return deque.slotPlace(deque.slot(index), row)
                }))
    }

    /// `LinkedList<T>`: its elements, front to back.
    public static func linkedList<Element>(_ element: IslandCodec<Element>) -> IslandCodec<LinkedList<Element>> {
        IslandCodec(
            encode: { (list: LinkedList<Element>, writer: inout IslandWriter) throws(Panic) in
                try IslandCodecs.sequence(list.elements[...], element, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> LinkedList<Element> in
                let list = LinkedList<Element>()
                for held in try IslandCodecs.repeated(element, try reader.length(), &reader) { list.pushBack(held) }
                return list
            },
            parts: IslandParts.listed(LinkedList<Element>.self, element, { (list: LinkedList<Element>, index: Swift.Int) in
                let places = list.places
                return index < places.count ? places[index] : nil
            }, lying: { (list: LinkedList<Element>, index: Swift.Int, row: IslandLentRow) -> PlaceAddress? in
                guard case .payload(let offset) = row else { return nil }
                return list.elementPlace(index, offset)
            }))
    }

    /// `BinaryHeap<T>`: the vector it is.
    public static func binaryHeap<Element>(
        _ element: IslandCodec<Element>, keys: IslandHeaping<Element> = .unasked
    ) -> IslandCodec<BinaryHeap<Element>> {
        let vector = vec(element)
        return IslandCodec(
            encode: { (heap: BinaryHeap<Element>, writer: inout IslandWriter) throws(Panic) in
                try vector.encode(heap.data, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> BinaryHeap<Element> in
                keys.made(try vector.decode(&reader))
            },
            parts: IslandParts.listed(BinaryHeap<Element>.self, element, { (heap: BinaryHeap<Element>, index: Swift.Int) in
                index < heap.values.count ? RawPointers.fixed(heap.values[index]) : nil
            }, lying: { (heap: BinaryHeap<Element>, index: Swift.Int, laid: IslandLentRow) -> PlaceAddress? in
                guard case .row(let row) = laid else { return nil }
                return heap.data.elementPlace(index, row)
            }))
    }
}
