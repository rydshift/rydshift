/// `&mut [T]`: `count` of the elements a place holds, from `start`, read and written where they
/// are, so what the program writes through it is the owner's. A copy views the same elements, as
/// a reborrow does; Rust keeps anything else from reaching them while they are borrowed.
public struct MutSlice<Subject> {
    /// What holds the elements: a vector, a run of the slots of a deque's ring, a boxed slice,
    /// or the place of an array, through its `MutRef`.
    enum Storage {
        case vector(Vec<Subject>)
        case deque(VecDeque<Subject>, Range<Swift.Int>)
        case boxed(Box<ArraySlice<Subject>>)
        case array(MutRef<[Subject]>)
        case slice(MutRef<ArraySlice<Subject>>)
    }

    let storage: Storage
    let start: Swift.Int
    public let count: Swift.Int
    /// How its elements are laid out, where a reference to one keeps where it lies.
    let row: ElementRow?

    init(_ storage: Storage, _ start: Swift.Int, _ count: Swift.Int, _ row: ElementRow? = nil) {
        self.storage = storage
        self.start = start
        self.count = count
        self.row = row
    }

    /// The same elements, each reference to one placed where it lies in `row`s.
    public func laidOut(_ row: ElementRow) -> MutSlice<Subject> {
        MutSlice(storage, start, count, row)
    }

    /// Where the element `index` of what holds them lies, laid out in `row`s.
    func elementPlace(_ index: Swift.Int, _ row: ElementRow) -> PlaceAddress? {
        let offset = Swift.UInt(index) &* row.size
        return switch storage {
        case .vector(let vector): vector.elementPlace(index, row)
        case .deque(let deque, let slots): deque.slotPlace(slots.lowerBound + index, row)
        case .boxed(let boxed): boxed.lying.at(offset)
        case .array(let place): place.placeAddress?.at(offset)
        case .slice(let place):
            if let viewed = place.window as? ViewedRun {
                viewed.lying(index, row)
            } else {
                (place.placeAddress ?? islandLying?.place)?.at(offset)
            }
        }
    }

    /// A vector's `DerefMut`: every element it holds.
    public init(vector: Vec<Subject>) {
        self.init(.vector(vector), 0, vector.elements.count)
    }

    /// The elements in the slots `slots` of a deque's ring.
    public init(deque: VecDeque<Subject>, _ slots: Range<Swift.Int>) {
        self.init(.deque(deque, slots), 0, slots.count)
    }

    /// A boxed slice's owned elements.
    public init(boxed: Box<ArraySlice<Subject>>) {
        self.init(.boxed(boxed), 0, boxed.value.count)
    }

    /// A `&mut [T; N]` unsized: every element of the array its reference reaches.
    public init(array: MutRef<[Subject]>) {
        self.init(.array(array), 0, array.value.count)
    }

    /// A mutable slice stored in a generic place: the window the place was made of, where it was.
    public init(slice: MutRef<ArraySlice<Subject>>) {
        if let held = slice.window as? HeldWindow<Subject> {
            self = held.window
            return
        }
        self.init(.slice(slice), 0, slice.value.count)
    }

    /// `Default` of `&mut [T]`: an empty mutable slice.
    public enum Default: DefaultWitness {
        public typealias Value = MutSlice<Subject>

        public static func `default`() throws(Panic) -> MutSlice<Subject> {
            var empty: [Subject] = []
            return MutSlice(array: MutRef(
                get: { empty },
                set: { (written: [Subject]) in empty = written }))
        }
    }

    /// Every element of what holds them.
    var elements: [Subject] {
        SharedElements.guarded { () -> [Subject] in
            switch storage {
            case .vector(let vector): vector.elements
            case .deque(let deque, let slots): slots.map(deque.held)
            case .boxed(let boxed): Swift.Array(boxed.value)
            case .array(let array): array.value
            case .slice(let slice): Swift.Array(slice.value)
            }
        }
    }

    /// Runs `change` on the elements of what holds them, which a vector changes in place; an
    /// array's place holds what `change` left once it ends, however it ends. `change` runs no code
    /// of the program's, as it may run under the elements' lock.
    func update<Changed, Failure: Error>(
        _ change: (inout [Subject]) throws(Failure) -> Changed
    ) throws(Failure) -> Changed {
        try SharedElements.guarded { () throws(Failure) -> Changed in
            switch storage {
            case .vector(let vector):
                return try change(&vector.elements)
            case .deque(let deque, let slots):
                var held = slots.map(deque.held)
                defer { for (offset, slot) in slots.enumerated() { deque.ring[slot] = held[offset] } }
                return try change(&held)
            case .boxed(let boxed):
                var held = Swift.Array(boxed.value)
                defer { boxed.value = Swift.ArraySlice(held) }
                return try change(&held)
            case .array(let array):
                var held = array.value
                defer { array.value = held }
                return try change(&held)
            case .slice(let slice):
                var held = Swift.Array(slice.value)
                defer { slice.value = ArraySlice(held) }
                return try change(&held)
            }
        }
    }

    /// Runs `change`, which may run the program's code, on its own elements as an array, which
    /// they are once it ends, however it ends: the elements of what holds them where it views
    /// them all in a program of one thread, and otherwise a copy, written back under the lock.
    func lend<Changed, Failure: Error>(
        _ change: (inout [Subject]) throws(Failure) -> Changed
    ) throws(Failure) -> Changed {
        if start == 0 && count == elements.count
            && !SharedElements.threaded.load(ordering: .acquiring)
        {
            return try update(change)
        }
        var held = Swift.Array(shared)
        defer {
            let bounds = start..<(start + count)
            update { (all: inout [Subject]) in all.replaceSubrange(bounds, with: held) }
        }
        return try change(&held)
    }

    /// Its positions run from zero, where an `ArraySlice`'s run from where it begins in what it
    /// views: a slice pattern reads either from its `startIndex` to its `endIndex`.
    public var startIndex: Swift.Int { 0 }

    public var endIndex: Swift.Int { count }

    /// The element at `position`, which is in bounds, read and written in place.
    public subscript(position: Swift.Int) -> Subject {
        get { elements[start + position] }
        nonmutating set {
            let index = start + position
            if case .boxed(let boxed) = storage {
                return SharedElements.guarded { () -> Void in
                    boxed.value[boxed.value.startIndex + index] = newValue
                }
            }
            update { (held: inout [Subject]) in held[index] = newValue }
        }
    }

    /// `&*slice`: its elements, borrowed to read.
    public var shared: ArraySlice<Subject> {
        elements[start..<(start + count)]
    }

    /// This window as the place generic code holds, which a trait requirement lends and a generic
    /// `&mut U` parameter takes where `U` is `[T]`.
    public var lent: MutRef<ArraySlice<Subject>> {
        MutRef(
            read: { self.shared },
            write: { (written: ArraySlice<Subject>) in
                let bounds = self.start..<(self.start + self.count)
                self.update { (all: inout [Subject]) in
                    all.replaceSubrange(bounds, with: written)
                }
            },
            exchange: nil, placeAddress: placedRow.flatMap { elementPlace(start, $0) }, window: HeldWindow(self))
    }

    public var genericPlace: MutRef<ArraySlice<Subject>> { lent }

    /// The elements at `bounds`, positions of this slice.
    func window(_ bounds: Swift.Range<Swift.Int>) -> MutSlice<Subject> {
        MutSlice(storage, start + bounds.lowerBound, bounds.count, row)
    }

    /// `&mut slice[start..end]`.
    public func range(_ start: Swift.UInt, _ end: Swift.UInt, at location: Location) throws(Panic) -> MutSlice<Subject> {
        window(try SliceRange.range(start, end, count, at: location))
    }

    /// `&mut slice[start..]`.
    public func from(_ start: Swift.UInt, at location: Location) throws(Panic) -> MutSlice<Subject> {
        window(try SliceRange.from(start, count, at: location))
    }

    /// `&mut slice[..end]`.
    public func to(_ end: Swift.UInt, at location: Location) throws(Panic) -> MutSlice<Subject> {
        try range(0, end, at: location)
    }

    /// `&mut slice[start..=end]`.
    public func through(_ start: Swift.UInt, _ end: Swift.UInt, at location: Location) throws(Panic) -> MutSlice<Subject> {
        window(try SliceRange.inclusive(start, end, false, count, at: location))
    }

    /// `&mut slice[range]`, of a range held as a value.
    public func within(_ range: RustRange<Swift.UInt>, at location: Location) throws(Panic) -> MutSlice<Subject> {
        try self.range(range.start, range.end, at: location)
    }

    /// `&mut slice[range]`, of an inclusive range held as a value, which names nothing once spent.
    public func inclusive(_ range: RustRangeInclusive<Swift.UInt>, at location: Location) throws(Panic) -> MutSlice<Subject> {
        window(try SliceRange.inclusive(range.start, range.end, range.exhausted, count, at: location))
    }

    /// `&mut slice[(start, end)]`, of a pair of `Bound`s.
    public func bounded(_ start: Bound<Swift.UInt>, _ end: Bound<Swift.UInt>, at location: Location) throws(Panic) -> MutSlice<Subject> {
        window(try SliceRange.bounded(start, end, count, at: location))
    }

    /// What the rest of a slice pattern lends: the elements past the first `prefix` and before
    /// the last `suffix`, which the pattern has checked there are.
    public func rest(_ prefix: Swift.Int, _ suffix: Swift.Int) -> MutSlice<Subject> {
        window(prefix..<(count - suffix))
    }

    /// The place of the element at `position`, which is in bounds: what a `&mut` of it is.
    public func place(_ position: Swift.Int) -> MutRef<Subject> {
        let made = MutRef(get: { self[position] }, set: { (written: Subject) in self[position] = written })
        guard let row = placedRow else { return made }
        return made.placed(at: elementPlace(start + position, row))
    }

    /// The place of each element: what `iter_mut` yields.
    public func places() -> [MutRef<Subject>] {
        (0..<count).map(place)
    }

    /// `first_mut`.
    public func firstMut() -> MutRef<Subject>? {
        count > 0 ? place(0) : nil
    }

    /// `last_mut`.
    public func lastMut() -> MutRef<Subject>? {
        count > 0 ? place(count - 1) : nil
    }

    /// `split_first_mut`: the place of the first element, and the elements after it.
    public func splitFirstMut() -> (MutRef<Subject>, MutSlice<Subject>)? {
        count > 0 ? (place(0), window(1..<count)) : nil
    }

    /// `split_first_mut` of objects of the runtime's, which a `&mut` of is the object.
    public func splitFirstObject() -> (Subject, MutSlice<Subject>)? {
        count > 0 ? (self[0], window(1..<count)) : nil
    }

    /// `split_last_mut`: the place of the last element, and the elements before it.
    public func splitLastMut() -> (MutRef<Subject>, MutSlice<Subject>)? {
        count > 0 ? (place(count - 1), window(0..<(count - 1))) : nil
    }

    /// `split_last_mut` of objects of the runtime's.
    public func splitLastObject() -> (Subject, MutSlice<Subject>)? {
        count > 0 ? (self[count - 1], window(0..<(count - 1))) : nil
    }

    /// `get_mut` of a position.
    /// `&slice[index]` where a reference to the element keeps where it lies, as an index of a
    /// slice panics past its end.
    public func element(_ index: Swift.UInt, at location: Location) throws(Panic) -> MutRef<Subject> {
        place(try Bounds.checked(index, count, at: location))
    }

    public func getMut(_ index: Swift.UInt) -> MutRef<Subject>? {
        index < Swift.UInt(count) ? place(Swift.Int(index)) : nil
    }

    /// `swap`: both positions checked as indexing checks them, `first` before `second`, at the
    /// caller's location, as Rust's tracks it.
    public func swap(_ first: Swift.UInt, _ second: Swift.UInt, at location: Location) throws(Panic) {
        let left = try start + Bounds.checked(first, count, at: location)
        let right = try start + Bounds.checked(second, count, at: location)
        if case .boxed(let boxed) = storage {
            return SharedElements.guarded { () -> Void in
                let first = boxed.value.startIndex
                boxed.value.swapAt(first + left, first + right)
            }
        }
        update { (held: inout [Subject]) in held.swapAt(left, right) }
    }

    /// `split_at_mut`: the elements before `middle`, and those from it.
    public func splitAtMut(_ middle: Swift.UInt, at location: Location) throws(Panic) -> (MutSlice<Subject>, MutSlice<Subject>) {
        guard middle <= Swift.UInt(count) else { try Panics.raise("mid > len", at: location) }
        let split = Swift.Int(middle)
        return (window(0..<split), window(split..<count))
    }

    /// `reverse`: each element swapped with its mirror, from the ends in.
    public func reverse() {
        update { (held: inout [Subject]) in
            var low = start
            var high = start + count - 1
            while low < high {
                held.swapAt(low, high)
                low += 1
                high -= 1
            }
        }
    }

    /// `rotate_left`: the first `middle` elements moved after the rest, each keeping its order.
    public func rotateLeft(_ middle: Swift.UInt) throws(Panic) {
        guard middle <= Swift.UInt(count) else {
            try Panics.raise(
                "assertion failed: mid <= self.len()", at: StdLocations.current.slices.rotateLeft)
        }
        let split = start + Swift.Int(middle)
        let bounds = start..<(start + count)
        update { (held: inout [Subject]) in
            let rotated = Swift.Array(held[split..<bounds.upperBound]) + Swift.Array(held[bounds.lowerBound..<split])
            held.replaceSubrange(bounds, with: rotated)
        }
    }

    /// A `&mut &[T]` of `held`, a place that keeps a shared slice as its `MutSlice`: the slice
    /// reads as its elements, and a part of them written back is that part of the same window, as
    /// the standard library's readers narrow the slice they are handed.
    public static func reslicing(_ held: MutRef<MutSlice<Subject>>) -> MutRef<ArraySlice<Subject>> {
        MutRef(
            get: { held.value.shared },
            set: { (written: ArraySlice<Subject>) in held.value = held.value.narrowed(to: written) }
        )
    }

    /// The runs `runs` gives of `shared`, each as the window of these elements it is.
    public func placing(_ runs: Iter<ArraySlice<Subject>>) -> MapIter<ArraySlice<Subject>, MutSlice<Subject>> {
        runs.map { (run: ArraySlice<Subject>) throws(Panic) in self.narrowed(to: run) }
    }

    /// The window of these elements `written`, a part of `shared`, holds; elements of no part of
    /// them are a slice of their own.
    func narrowed(to written: ArraySlice<Subject>) -> MutSlice<Subject> {
        if written.startIndex >= start && written.endIndex <= start + count {
            return MutSlice(storage, written.startIndex, written.count, row)
        }
        var detached = Swift.Array(written)
        return MutSlice(array: MutRef(get: { detached }, set: { (replaced: [Subject]) in detached = replaced }))
    }

    /// The `&mut [T; N]` the rest of an array's pattern lends: the elements of the array `array`
    /// reaches past the first `prefix` and before the last `suffix`, written back in their place.
    public static func arrayRest(_ array: MutRef<[Subject]>, _ prefix: Swift.Int, _ suffix: Swift.Int) -> MutRef<[Subject]> {
        MutRef(
            get: {
                let held = array.value
                return Swift.Array(held[prefix..<(held.count - suffix)])
            },
            set: { (written: [Subject]) in
                let length = array.value.count
                array.value.replaceSubrange(prefix..<(length - suffix), with: written)
            }
        )
    }
}

/// A window a place was made of, which a `MutRef` holds.
final class HeldWindow<Subject> {
    let window: MutSlice<Subject>

    init(_ window: MutSlice<Subject>) {
        self.window = window
    }
}
