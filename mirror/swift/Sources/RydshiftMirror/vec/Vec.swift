/// `Vec<T>`: elements in a buffer the vector alone holds. A move of a vector shares the object,
/// which Rust never reaches again through the place it moved from, so a `&mut` of a vector is
/// the vector itself.
public final class Vec<T> {
    public var elements: [T]

    public init(elements: [T]) {
        self.elements = elements
    }

    /// `Vec::new`.
    public convenience init() {
        self.init(elements: [])
    }

    /// `mem::replace` of the vector a `&mut` is: it holds `other`'s elements, and what it held
    /// is a vector of its own.
    public func replace(with other: Vec<T>) -> Vec<T> {
        let old = Vec(elements: elements)
        elements = other.elements
        return old
    }

    /// `mem::swap` of two vectors.
    public func swap(with other: Vec<T>) {
        Swift.swap(&elements, &other.elements)
    }

    /// `Vec::with_capacity`.
    public static func withCapacity(_ capacity: Swift.UInt) -> Vec<T> {
        let vector = Vec<T>()
        vector.elements.reserveCapacity(Swift.Int(clamping: capacity))
        return vector
    }

    /// `vec![value; count]`: `count - 1` clones of `value`, made in order, then `value` itself,
    /// as Rust's `extend_with` moves it in last.
    public static func fromElem<Cloned: CloneWitness>(
        _ value: T, _ count: Swift.UInt, _ witness: Cloned.Type
    ) throws(Panic) -> Vec<T> where Cloned.Value == T {
        let vector = Vec<T>()
        guard count > 0 else { return vector }
        vector.elements.reserveCapacity(Swift.Int(clamping: count))
        for _ in 1..<count {
            vector.elements.append(try Cloned.clone(value))
        }
        vector.elements.append(value)
        return vector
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

    public func push(_ value: T) {
        elements.append(value)
    }

    public func pop() -> T? {
        elements.popLast()
    }

    public func clear() {
        elements.removeAll(keepingCapacity: true)
    }


    /// The position of `index` in the elements, which indexing panics where it is out of
    /// bounds, as Rust's does.
    public func checked(_ index: Swift.UInt) throws(Panic) -> Swift.Int {
        try Bounds.checked(index, elements.count)
    }

    /// `Vec::insert`.
    public func insert(_ index: Swift.UInt, _ value: T) throws(Panic) {
        guard index <= len else {
            try Panics.raise("insertion index (is \(index)) should be <= len (is \(len))")
        }
        elements.insert(value, at: Swift.Int(index))
    }

    /// `Vec::remove`.
    public func remove(_ index: Swift.UInt) throws(Panic) -> T {
        guard index < len else {
            try Panics.raise("removal index (is \(index)) should be < len (is \(len))")
        }
        return elements.remove(at: Swift.Int(index))
    }

    /// `Vec::truncate`.
    public func truncate(_ length: Swift.UInt) {
        if length < len {
            elements.removeLast(elements.count - Swift.Int(length))
        }
    }

    /// Takes `other`'s elements in place of its own, as an assignment through a `&mut Vec` does.
    public func replace(with other: Vec<T>) {
        elements = other.elements
    }
}

/// Indexing by a position, which panics with Rust's message where the position is past the end.
public enum Bounds {
    public static func checked(_ index: Swift.UInt, _ count: Swift.Int) throws(Panic) -> Swift.Int {
        guard index < Swift.UInt(count) else {
            try Panics.raise("index out of bounds: the len is \(count) but the index is \(index)")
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
    public enum Default: DefaultWitness {
        public typealias Value = Vec<T>

        public static func `default`() throws(Panic) -> Vec<T> { Vec() }
    }

    /// `Clone` of a vector: a vector of its elements' clones.
    public enum Clone<Element: CloneWitness>: CloneWitness where Element.Value == T {
        public typealias Value = Vec<T>

        public static func clone(_ value: Vec<T>) throws(Panic) -> Vec<T> {
            var elements: [T] = []
            elements.reserveCapacity(value.elements.count)
            for element in value.elements {
                elements.append(try Element.clone(element))
            }
            return Vec(elements: elements)
        }
    }

    /// `PartialEq` of vectors: as long, and no element unequal to the other's at its position,
    /// as Rust's slices compare by each element's `ne`.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = Vec<T>
        public typealias Other = Vec<Element.Other>

        public static func eq(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other.elements, Element.self)
        }
    }

    /// A vector against an array.
    public enum PartialEqArray<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = Vec<T>
        public typealias Other = [Element.Other]

        public static func eq(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other, Element.self)
        }
    }

    /// A vector against a slice.
    public enum PartialEqSlice<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = Vec<T>
        public typealias Other = ArraySlice<Element.Other>

        public static func eq(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other, Element.self)
        }
    }
}
