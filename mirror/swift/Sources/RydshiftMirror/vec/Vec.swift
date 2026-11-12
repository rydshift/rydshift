/// `Vec<T>`: elements in a buffer the vector alone holds. A move of a vector shares the object,
/// which Rust never reaches again through the place it moved from, so a `&mut` of a vector is
/// the vector itself.
public final class Vec<T> {
    public var elements: [T]
    /// What its capacity grows by, and `RawVec`'s cap (`Capacity.swift`).
    var growth: VecGrowth
    var cap: Cap

    init(elements: [T], growth: VecGrowth, cap: Cap) {
        self.elements = elements
        self.growth = growth
        self.cap = cap
    }

    /// A vector of `elements` as long as its capacity: an array's, a boxed slice's.
    public convenience init(elements: [T], growth: VecGrowth) {
        self.init(elements: elements, growth: growth, cap: Swift.UInt(elements.count))
    }

    /// `Vec::new`.
    public convenience init(growth: VecGrowth) {
        self.init(elements: [], growth: growth, cap: 0)
    }

    /// The vector as generic code on the other side of a call holds it: each element as that
    /// side holds the element's type, in a buffer of the same capacity and growth.
    public func crossed<Crossed>(_ each: (T) throws(Panic) -> Crossed) throws(Panic) -> Vec<Crossed> {
        Vec<Crossed>(elements: try elements.map(each), growth: growth, cap: cap)
    }

    /// `mem::replace` of the vector a `&mut` is, and an assignment through one: it holds
    /// `other`'s elements, and what it held is a vector of its own.
    public func replace(with other: Vec<T>) -> Vec<T> {
        let old = Vec(elements: elements, growth: growth, cap: cap)
        elements = other.elements
        growth = other.growth
        cap = other.cap
        return old
    }

    /// `mem::swap` of two vectors.
    public func swap(with other: Vec<T>) {
        if self === other { return }
        Swift.swap(&elements, &other.elements)
        Swift.swap(&growth, &other.growth)
        Swift.swap(&cap, &other.cap)
    }

    /// `Vec::with_capacity`.
    public static func withCapacity(_ capacity: Swift.UInt, _ growth: VecGrowth) throws(Panic) -> Vec<T> {
        let vector = Vec<T>(elements: [], growth: growth, cap: try checkedCap(capacity, growth))
        // Zero-sized elements take no room, however many are asked for.
        if growth.element?.isZeroSized != true {
            vector.elements.reserveCapacity(Swift.Int(clamping: capacity))
        }
        return vector
    }

    /// `vec![value; count]`: `count - 1` clones of `value`, made in order, then `value` itself,
    /// as Rust's `extend_with` moves it in last. `dropping` is the elements' glue, where they
    /// have any: a count of zero drops `value`, and a clone that panics drops `value`, then the
    /// clones made, in order, as `extend_with` and then `from_elem` unwind.
    public static func fromElem<Cloned: CloneWitness>(
        _ value: T, _ count: Swift.UInt, _ witness: Cloned.Type, _ growth: VecGrowth,
        _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<T> where Cloned.Value == T {
        let vector: Vec<T>
        do {
            vector = try withCapacity(count, growth)
        } catch let panic {
            if let dropping { Panics.unwinding(panic) { () throws(Panic) in try dropping(value) } }
            throw panic
        }
        guard count > 0 else {
            try dropping?(value)
            return vector
        }
        for _ in 1..<count {
            do {
                vector.elements.append(try Cloned.clone(
                    value, at: StdLocations.current.collections.vecExtendWithClone))
            } catch let panic {
                if let dropping {
                    Panics.unwinding(panic) { () throws(Panic) in
                        try dropping(value)
                        try Panics.dropAll(vector.elements, dropping)
                    }
                }
                throw panic
            }
        }
        vector.elements.append(value)
        return vector
    }

    /// `<[T]>::to_vec`, which a vector's `Clone` is: a clone of each element, in order. `dropping`
    /// is the elements' glue, where they have any: a clone that panics drops those made before
    /// it, in order, as the guard of `to_vec` leaves them to the vector's drop.
    public static func cloned<Cloned: CloneWitness, Elements: Collection>(
        _ elements: Elements, _ witness: Cloned.Type, _ growth: VecGrowth,
        _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<T> where Cloned.Value == T, Elements.Element == T {
        Vec(elements: try clonedElements(
            elements, witness, at: StdLocations.current.collections.vecCloneElement, dropping),
            growth: growth)
    }

    /// A clone of each of `elements`, in order, each clone called `at` the standard library's
    /// call of it; a clone that panics drops those made before it, in order.
    public static func clonedElements<Cloned: CloneWitness, Elements: Collection>(
        _ elements: Elements, _ witness: Cloned.Type, at location: Location,
        _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> [T] where Cloned.Value == T, Elements.Element == T {
        var made: [T] = []
        made.reserveCapacity(elements.count)
        for element in elements {
            do {
                made.append(try Cloned.clone(element, at: location))
            } catch let panic {
                if let dropping {
                    let left = made
                    Panics.unwinding(panic) { () throws(Panic) in try Panics.dropAll(left, dropping) }
                }
                throw panic
            }
        }
        return made
    }

    /// `Clone` of the vector: `to_vec` of its elements, which grows as it does.
    public func clone<Cloned: CloneWitness>(
        _ witness: Cloned.Type, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<T> where Cloned.Value == T {
        try Vec.cloned(elements, witness, growth, dropping)
    }

    /// `len`.
    public var len: Swift.UInt {
        Swift.UInt(elements.count)
    }

    public var isEmpty: Swift.Bool {
        elements.isEmpty
    }

    /// The place of the element at `index`, which is in range: what `iter_mut` yields of it.
    public func place(_ index: Swift.Int) -> MutRef<T> {
        MutRef(get: { self.elements[index] }, set: { written in self.elements[index] = written })
    }

    /// The place of each element: what `iter_mut` yields.
    public func places() -> [MutRef<T>] {
        elements.indices.map { (index: Swift.Int) in place(index) }
    }

    /// `Vec::append`: every element of `other` moved to the end, in order, `other` left empty.
    public func append(_ other: Vec<T>) throws(Panic) {
        try reserve(other.len)
        elements.append(contentsOf: other.elements)
        other.elements.removeAll()
    }

    public func push(_ value: T) throws(Panic) {
        try growOne()
        elements.append(value)
    }

    public func pop() -> T? {
        elements.popLast()
    }

    public func clear() {
        elements.removeAll(keepingCapacity: true)
    }

    /// `Vec::clear` of elements with glue: each dropped in order, as `truncate(0)` drops them.
    public func clear(_ dropping: (T) throws(Panic) -> Void) throws(Panic) {
        try truncate(0, dropping)
    }


    /// `Vec::insert`.
    public func insert(_ index: Swift.UInt, _ value: T, at location: Location) throws(Panic) {
        guard index <= len else {
            try Panics.raise("insertion index (is \(index)) should be <= len (is \(len))", at: location)
        }
        try growOne()
        elements.insert(value, at: Swift.Int(index))
    }

    /// `Vec::remove`.
    public func remove(_ index: Swift.UInt, at location: Location) throws(Panic) -> T {
        guard index < len else {
            try Panics.raise("removal index (is \(index)) should be < len (is \(len))", at: location)
        }
        return elements.remove(at: Swift.Int(index))
    }

    /// `Vec::retain`: each element tested in order, those rejected removed, and dropped by
    /// `dropping` as they are. A panic of `keep` or of a drop leaves the elements not yet tested
    /// behind those it kept.
    public func retain(
        _ keep: (T) throws(Panic) -> Swift.Bool, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        var kept = 0
        var tested = 0
        defer { elements.removeSubrange(kept..<tested) }
        while tested < elements.count {
            let element = elements[tested]
            let keeps = try keep(element)
            tested += 1
            if keeps {
                if kept != tested - 1 { elements[kept] = element }
                kept += 1
            } else if let dropping {
                try dropping(element)
            }
        }
    }

    /// `Vec::retain_mut`: `retain`, each element handed as a reference to its place, which `keep`
    /// may change before it decides.
    public func retainMut(
        _ keep: (MutRef<T>) throws(Panic) -> Swift.Bool, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        var kept = 0
        var tested = 0
        defer { elements.removeSubrange(kept..<tested) }
        while tested < elements.count {
            let place = tested
            let keeps = try keep(MutRef(get: { self.elements[place] }, set: { self.elements[place] = $0 }))
            tested += 1
            if keeps {
                if kept != place { elements[kept] = elements[place] }
                kept += 1
            } else if let dropping {
                try dropping(elements[place])
            }
        }
    }

    /// `Vec::dedup`: each element compared, `eq`, with the last one kept before it, and removed
    /// where they are equal, as `dedup_by` compares.
    public func dedup<Equal: PartialEqWitness>(
        _ equal: Equal.Type, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Equal.Value == T, Equal.Other == T {
        try dedupByValue({ (current: T, previous: T) throws(Panic) in
            try Equal.eq(current, previous, at: StdLocations.current.collections.vecDedupEq)
        }, dropping)
    }

    /// `Vec::dedup_by_key`: the key of each element, then of the last one kept, compared by `eq`.
    /// Each element is handed to `key` as a reference to its place.
    /// The two keys are temporaries of the comparison, dropped the later first once it ends, as
    /// it panics too, and before what it removes.
    public func dedupByKey<K, Equal: PartialEqWitness>(
        _ key: (MutRef<T>) throws(Panic) -> K, _ equal: Equal.Type,
        _ dropping: ((T) throws(Panic) -> Void)? = nil, _ dropKey: ((K) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Equal.Value == K, Equal.Other == K {
        try dedupBy({ (current: MutRef<T>, previous: MutRef<T>) throws(Panic) in
            let currentKey = try key(current)
            let previousKey: K
            do throws(Panic) {
                previousKey = try key(previous)
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try dropKey?(currentKey) }
                throw panic
            }
            let dropKeys = { () throws(Panic) -> Void in
                guard let dropKey else { return }
                try Panics.withCleanup({ () throws(Panic) in try dropKey(previousKey) }) { () throws(Panic) in
                    try dropKey(currentKey)
                }
            }
            let same: Swift.Bool
            do throws(Panic) {
                same = try Equal.eq(
                    currentKey, previousKey, at: StdLocations.current.collections.vecDedupByKeyEq)
            } catch let panic {
                Panics.unwinding(panic, dropKeys)
                throw panic
            }
            try dropKeys()
            return same
        }, dropping)
    }

    /// `Vec::dedup_by_key` of objects of the runtime's, where a `&mut` of one is the object.
    public func dedupByKeyValue<K, Equal: PartialEqWitness>(
        _ key: (T) throws(Panic) -> K, _ equal: Equal.Type,
        _ dropping: ((T) throws(Panic) -> Void)? = nil, _ dropKey: ((K) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Equal.Value == K, Equal.Other == K {
        try dedupByKey(
            { (value: MutRef<T>) throws(Panic) in try key(value.value) }, equal, dropping, dropKey)
    }

    /// `dedup_by` of objects of the runtime's, or of values compared as they are, where a
    /// `&mut` of one is the object.
    public func dedupByValue(
        _ sameBucket: (T, T) throws(Panic) -> Swift.Bool, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        try dedupBy({ (current: MutRef<T>, previous: MutRef<T>) throws(Panic) in
            try sameBucket(current.value, previous.value)
        }, dropping)
    }

    /// `Vec::dedup_by`: each element, and the last one kept before it, handed to `sameBucket` as
    /// references to their places, and the first removed where it says so, dropped by `dropping`
    /// as it is. A panic of `sameBucket` or of a drop leaves the elements not yet read behind
    /// those kept.
    public func dedupBy(
        _ sameBucket: (MutRef<T>, MutRef<T>) throws(Panic) -> Swift.Bool,
        _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        guard elements.count > 1 else { return }
        var written = 1
        var read = 1
        defer { elements.removeSubrange(written..<read) }
        while read < elements.count {
            let (current, previous) = (read, written - 1)
            let same = try sameBucket(
                MutRef(get: { self.elements[current] }, set: { self.elements[current] = $0 }),
                MutRef(get: { self.elements[previous] }, set: { self.elements[previous] = $0 }))
            read += 1
            if !same {
                if written != current { elements[written] = elements[current] }
                written += 1
            } else if let dropping {
                try dropping(elements[current])
            }
        }
    }

    /// `Vec::swap_remove`: the element at `index`, the last one moved into its place.
    public func swapRemove(_ index: Swift.UInt) throws(Panic) -> T {
        guard index < len else {
            try Panics.raise(
                "swap_remove index (is \(index)) should be < len (is \(len))",
                at: StdLocations.current.collections.vecSwapRemove)
        }
        let position = Swift.Int(index)
        elements.swapAt(position, elements.count - 1)
        return elements.removeLast()
    }

    /// `Vec::split_off`: the elements from `at` on, as a vector of their own.
    public func splitOff(_ at: Swift.UInt, at location: Location) throws(Panic) -> Vec<T> {
        guard at <= len else {
            try Panics.raise("`at` split index (is \(at)) should be <= len (is \(len))", at: location)
        }
        let position = Swift.Int(at)
        let rest = Vec(
            elements: Array(elements[position...]), growth: growth,
            cap: try Vec.checkedCap(len - at, growth))
        elements.removeSubrange(position...)
        return rest
    }

    /// `Vec::truncate`.
    public func truncate(_ length: Swift.UInt) {
        if length < len {
            elements.removeLast(elements.count - Swift.Int(length))
        }
    }

    /// `Vec::truncate` of elements with glue: the vector shortened first, then each cut element
    /// dropped in order, the rest still dropped as one panics.
    public func truncate(_ length: Swift.UInt, _ dropping: (T) throws(Panic) -> Void) throws(Panic) {
        guard length < len else { return }
        let cut = Swift.Array(elements[Swift.Int(length)...])
        elements.removeLast(cut.count)
        try Panics.dropAll(cut, dropping)
    }

    /// `Vec::resize`: growing, clones of `value` pushed in order, then `value`, as `extend_with`
    /// moves it in last; otherwise the elements past `length` cut off, then `value` unused.
    /// `dropping` is the elements' glue, where they have any: the cut elements are dropped in
    /// order, then `value`, and a clone that panics drops `value`, leaving the clones made.
    public func resize<Cloned: CloneWitness>(
        _ length: Swift.UInt, _ value: T, _ witness: Cloned.Type,
        _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Cloned.Value == T {
        guard length > len else {
            let cut = Swift.Array(elements[Swift.Int(length)...])
            elements.removeLast(cut.count)
            guard let dropping else { return }
            try Panics.withCleanup(
                { () throws(Panic) in try Panics.dropAll(cut, dropping) },
                { () throws(Panic) in try dropping(value) })
            return
        }
        let added = length - len
        do {
            try reserve(added)
        } catch let panic {
            if let dropping { Panics.unwinding(panic) { () throws(Panic) in try dropping(value) } }
            throw panic
        }
        for _ in 1..<added {
            do {
                elements.append(try Cloned.clone(
                    value, at: StdLocations.current.collections.vecExtendWithClone))
            } catch let panic {
                if let dropping {
                    Panics.unwinding(panic) { () throws(Panic) in try dropping(value) }
                }
                throw panic
            }
        }
        elements.append(value)
    }

    /// `Vec::resize_with`: growing, what `make` gives pushed in order, each in place before the
    /// next is made; otherwise the elements past `length` cut off and dropped in order by
    /// `dropping`, the rest still dropped as one panics.
    public func resizeWith(
        _ length: Swift.UInt, _ make: () throws(Panic) -> T, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        guard length > len else {
            if let dropping { try truncate(length, dropping) } else { truncate(length) }
            return
        }
        let added = length - len
        try reserve(added)
        for _ in 0..<added {
            let made = try make()
            elements.append(made)
        }
    }
}

/// Indexing by a position, which panics with Rust's message where the position is past the end.
public enum Bounds {
    public static func checked(_ index: Swift.UInt, _ count: Swift.Int, at location: Location) throws(Panic) -> Swift.Int {
        guard index < Swift.UInt(count) else {
            try Panics.raise("index out of bounds: the len is \(count) but the index is \(index)", at: location)
        }
        return Swift.Int(index)
    }
}

extension Vec {
    /// `Debug` of a vector, a list of its elements' `Debug`.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = Vec<T>

        public static func fmt(_ value: Vec<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, value.elements, Element.self)
        }
    }

    /// `Default` of a vector: an empty one.
    public enum Default<Items: TableItemsKind>: DefaultWitness {
        public typealias Value = Vec<T>

        public static func `default`() throws(Panic) -> Vec<T> { Vec(growth: VecGrowth(Items.self)) }
    }

    /// `Clone` of a vector of elements without glue: a vector of their clones. One of elements
    /// with glue is `cloned`, handed it.
    public enum Clone<Element: CloneWitness>: CloneWitness where Element.Value == T {
        public typealias Value = Vec<T>

        public static func clone(_ value: Vec<T>, at location: Location) throws(Panic) -> Vec<T> {
            try Vec.cloned(value.elements, Element.self, value.growth)
        }
    }

    /// `Clone` handed through generic code where elements have glue. A clone that panics drops
    /// every element it made before the panic.
    public enum CloneDropping<Element: CloneWitness, Glue: DropGlue>: CloneWitness
    where Element.Value == T, Glue.Value == T {
        public typealias Value = Vec<T>

        public static func clone(_ value: Vec<T>, at location: Location) throws(Panic) -> Vec<T> {
            try Vec.cloned(value.elements, Element.self, value.growth) {
                (element: T) throws(Panic) in
                try Glue.drop(element)
            }
        }
    }

    /// `PartialEq` of vectors: as long, and no element unequal to the other's at its position,
    /// as Rust's slices compare by each element's `ne`.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = Vec<T>
        public typealias Other = Vec<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other.elements, Element.self)
        }
    }

    /// A vector against an array.
    public enum PartialEqArray<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = Vec<T>
        public typealias Other = [Element.Other]

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other, Element.self)
        }
    }

    /// A vector against a slice.
    public enum PartialEqSlice<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = Vec<T>
        public typealias Other = ArraySlice<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other, Element.self)
        }
    }
}
