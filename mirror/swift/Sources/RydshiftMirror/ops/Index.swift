// `Index` and `IndexMut` as witnesses, and a vector's by a position.

/// `Index<Idx>` of `Value`: a shared borrow of an `Output`, which Swift holds as the value.
public protocol IndexWitness {
    associatedtype Value
    associatedtype Idx
    associatedtype Output
    static func index(_ value: Value, _ index: Idx, at location: Location) throws(Panic) -> Output
    /// The same, as the place of what it lends where the impl keeps that.
    static func indexLent(_ value: MutRef<Value>, _ index: Idx, at location: Location) throws(Panic) -> MutRef<Output>
}

extension IndexWitness {
    public static func indexLent(_ value: MutRef<Value>, _ index: Idx, at location: Location) throws(Panic)
        -> MutRef<Output>
    {
        RawPointers.fixed(try self.index(value.value, index, at: location))
    }
}

/// `IndexMut<Idx>` of `Value`, whose `Lent` is a `&mut` of the `Output` of `Bound0`, its impl of
/// `Index`.
public protocol IndexMutWitness {
    associatedtype Value
    associatedtype Idx
    associatedtype Lent
    associatedtype Bound0: IndexWitness where Bound0.Value == Value, Bound0.Idx == Idx
    static func indexMut(
        _ value: MutRef<Value>, _ index: Idx, at location: Location
    ) throws(Panic) -> Lent
}

/// How a sequence implementing range indexing exposes its shared and mutable elements.
public protocol RangeIndexAccess {
    associatedtype Value
    associatedtype Element
    static func shared(_ value: Value) -> ArraySlice<Element>
    static func mutable(_ value: MutRef<Value>) -> MutSlice<Element>
}

/// `Index<Idx>` of a sequence by range bounds: the slice those bounds name.
public enum IndexRange<Access: RangeIndexAccess, Bounds: RangeBoundsWitness>: IndexWitness
where Bounds.Bounded == Swift.UInt {
    public typealias Value = Access.Value
    public typealias Idx = Bounds.Value
    public typealias Output = ArraySlice<Access.Element>

    public static func index(
        _ value: Access.Value, _ index: Bounds.Value, at location: Location
    ) throws(Panic) -> ArraySlice<Access.Element> {
        try Slices.bounded(
            Access.shared(value), try Bounds.startBound(index), try Bounds.endBound(index),
            at: location)
    }
}

/// `IndexMut<Idx>` of a sequence by range bounds: the mutable slice those bounds name.
public enum IndexMutRange<Access: RangeIndexAccess, Bounds: RangeBoundsWitness>: IndexMutWitness
where Bounds.Bounded == Swift.UInt {
    public typealias Value = Access.Value
    public typealias Idx = Bounds.Value
    public typealias Lent = MutSlice<Access.Element>
    public typealias Bound0 = IndexRange<Access, Bounds>

    public static func indexMut(
        _ value: MutRef<Access.Value>, _ index: Bounds.Value, at location: Location
    ) throws(Panic) -> MutSlice<Access.Element> {
        let slice = Access.mutable(value)
        return try slice.bounded(
            try Bounds.startBound(index), try Bounds.endBound(index), at: location)
    }
}

public enum VecRangeAccess<Held>: RangeIndexAccess {
    public typealias Value = Vec<Held>
    public typealias Element = Held

    public static func shared(_ value: Vec<Held>) -> ArraySlice<Held> { value.elements[...] }
    public static func mutable(_ value: MutRef<Vec<Held>>) -> MutSlice<Held> {
        MutSlice(vector: value.value)
    }
}

public enum ArrayRangeAccess<Held>: RangeIndexAccess {
    public typealias Value = [Held]
    public typealias Element = Held

    public static func shared(_ value: [Held]) -> ArraySlice<Held> { value[...] }
    public static func mutable(_ value: MutRef<[Held]>) -> MutSlice<Held> { MutSlice(array: value) }
}

public enum SliceRangeAccess<Held>: RangeIndexAccess {
    public typealias Value = ArraySlice<Held>
    public typealias Element = Held

    public static func shared(_ value: ArraySlice<Held>) -> ArraySlice<Held> { value }
    public static func mutable(_ value: MutRef<ArraySlice<Held>>) -> MutSlice<Held> {
        MutSlice(slice: value)
    }
}

/// How `str` and `String` expose the text their range indexing borrows.
public protocol TextRangeAccess {
    associatedtype Value
    static func shared(_ value: Value) -> Str
    static func mutable(_ value: MutRef<Value>) -> MutRef<Str>
}

public enum StrRangeAccess: TextRangeAccess {
    public typealias Value = Str

    public static func shared(_ value: Str) -> Str { value }
    public static func mutable(_ value: MutRef<Str>) -> MutRef<Str> { value }
}

public enum StringRangeAccess: TextRangeAccess {
    public typealias Value = RustString

    public static func shared(_ value: RustString) -> Str { value.str }
    public static func mutable(_ value: MutRef<RustString>) -> MutRef<Str> {
        value.value.lentStr()
    }
}

public enum TextIndexRange<Access: TextRangeAccess, Bounds: RangeBoundsWitness>: IndexWitness
where Bounds.Bounded == Swift.UInt {
    public typealias Value = Access.Value
    public typealias Idx = Bounds.Value
    public typealias Output = Str

    public static func index(
        _ value: Access.Value, _ index: Bounds.Value, at location: Location
    ) throws(Panic) -> Str {
        try Access.shared(value).bounded(
            try Bounds.startBound(index), try Bounds.endBound(index), at: location)
    }
}

public enum TextIndexMutRange<Access: TextRangeAccess, Bounds: RangeBoundsWitness>:
    IndexMutWitness where Bounds.Bounded == Swift.UInt
{
    public typealias Value = Access.Value
    public typealias Idx = Bounds.Value
    public typealias Lent = MutRef<Str>
    public typealias Bound0 = TextIndexRange<Access, Bounds>

    public static func indexMut(
        _ value: MutRef<Access.Value>, _ index: Bounds.Value, at location: Location
    ) throws(Panic) -> MutRef<Str> {
        let text = Access.mutable(value)
        let positions = try SliceRange.bounded(
            try Bounds.startBound(index), try Bounds.endBound(index), text.value.bytes.count,
            at: location)
        _ = try text.value.range(
            Swift.UInt(positions.lowerBound), Swift.UInt(positions.upperBound), at: location)
        return MutRef(
            get: {
                text.value.between(
                    Swift.UInt(positions.lowerBound), Swift.UInt(positions.upperBound))
            },
            set: { (written: Str) in
                guard written.bytes.count == positions.count else {
                    preconditionFailure("a write through `&mut str` changed its byte length")
                }
                var bytes = Swift.Array(text.value.bytes)
                bytes.replaceSubrange(positions, with: written.bytes)
                text.value = Str(bytes: bytes[...])
            })
    }
}

extension Vec {
    /// `Index<usize>` of a vector: the element at the position, which panics past its end.
    public enum IndexPosition: IndexWitness {
        public typealias Value = Vec<Held>
        public typealias Idx = Swift.UInt
        public typealias Output = Held

        public static func index(
            _ value: Vec<Held>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> Held {
            let position = try Bounds.checked(index, value.elements.count, at: location)
            return value.elements[position]
        }
    }

    /// `IndexMut<usize>` of a vector: the place of the element at the position, which panics past
    /// its end.
    public enum IndexMutPosition: IndexMutWitness {
        public typealias Value = Vec<Held>
        public typealias Idx = Swift.UInt
        public typealias Lent = MutRef<Held>
        public typealias Bound0 = IndexPosition

        public static func indexMut(
            _ value: MutRef<Vec<Held>>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> MutRef<Held> {
            let vector = value.value
            let position = try Bounds.checked(index, vector.elements.count, at: location)
            return MutRef(
                get: { vector.elements[position] },
                set: { (written: Held) in vector.elements[position] = written })
        }
    }

    /// `IndexMut<usize>` of a vector whose elements are runtime objects: the object at the
    /// position, which panics past the vector's end.
    public enum IndexMutObject: IndexMutWitness {
        public typealias Value = Vec<Held>
        public typealias Idx = Swift.UInt
        public typealias Lent = Held
        public typealias Bound0 = IndexPosition

        public static func indexMut(
            _ value: MutRef<Vec<Held>>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> Held {
            let vector = value.value
            let position = try Bounds.checked(index, vector.elements.count, at: location)
            return vector.elements[position]
        }
    }
}

extension Swift.Array {
    /// `Index<usize>` of an array: the element at the position, which panics past its end.
    public enum IndexPosition: IndexWitness {
        public typealias Value = [Element]
        public typealias Idx = Swift.UInt
        public typealias Output = Element

        public static func index(
            _ value: [Element], _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> Element {
            let position = try Bounds.checked(index, value.count, at: location)
            return value[position]
        }
    }

    /// `IndexMut<usize>` of an array: the place of the element at the position.
    public enum IndexMutPosition: IndexMutWitness {
        public typealias Value = [Element]
        public typealias Idx = Swift.UInt
        public typealias Lent = MutRef<Element>
        public typealias Bound0 = IndexPosition

        public static func indexMut(
            _ value: MutRef<[Element]>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> MutRef<Element> {
            let position = try Bounds.checked(index, value.value.count, at: location)
            return MutRef(
                get: { value.value[position] },
                set: { (written: Element) in value.value[position] = written })
        }
    }

    /// `IndexMut<usize>` of an array whose elements are runtime objects.
    public enum IndexMutObject: IndexMutWitness {
        public typealias Value = [Element]
        public typealias Idx = Swift.UInt
        public typealias Lent = Element
        public typealias Bound0 = IndexPosition

        public static func indexMut(
            _ value: MutRef<[Element]>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> Element {
            let position = try Bounds.checked(index, value.value.count, at: location)
            return value.value[position]
        }
    }
}

extension VecDeque {
    /// `Index<usize>` of a deque: the element at the position, which panics past its end.
    public enum IndexPosition: IndexWitness {
        public typealias Value = VecDeque<Held>
        public typealias Idx = Swift.UInt
        public typealias Output = Held

        public static func index(
            _ value: VecDeque<Held>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> Held {
            try value.index(index, at: location)
        }
    }

    /// `IndexMut<usize>` of a deque: the place of the element at the position.
    public enum IndexMutPosition: IndexMutWitness {
        public typealias Value = VecDeque<Held>
        public typealias Idx = Swift.UInt
        public typealias Lent = MutRef<Held>
        public typealias Bound0 = IndexPosition

        public static func indexMut(
            _ value: MutRef<VecDeque<Held>>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> MutRef<Held> {
            try value.value.indexMut(index, at: location)
        }
    }

    /// `IndexMut<usize>` of a deque whose elements are runtime objects.
    public enum IndexMutObject: IndexMutWitness {
        public typealias Value = VecDeque<Held>
        public typealias Idx = Swift.UInt
        public typealias Lent = Held
        public typealias Bound0 = IndexPosition

        public static func indexMut(
            _ value: MutRef<VecDeque<Held>>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> Held {
            try value.value.index(index, at: location)
        }
    }
}

extension Slices {
    /// `Index<usize>` of a slice: the element at the position.
    public enum IndexPosition: IndexWitness {
        public typealias Value = ArraySlice<Held>
        public typealias Idx = Swift.UInt
        public typealias Output = Held

        public static func index(
            _ value: ArraySlice<Held>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> Held {
            try Slices.element(value, index, at: location)
        }
    }

    /// `IndexMut<usize>` of a slice: the place of the element at the position.
    public enum IndexMutPosition: IndexMutWitness {
        public typealias Value = ArraySlice<Held>
        public typealias Idx = Swift.UInt
        public typealias Lent = MutRef<Held>
        public typealias Bound0 = IndexPosition

        public static func indexMut(
            _ value: MutRef<ArraySlice<Held>>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> MutRef<Held> {
            let slice = MutSlice(slice: value)
            let position = try Bounds.checked(index, slice.count, at: location)
            return slice.place(position)
        }
    }

    /// `IndexMut<usize>` of a slice whose elements are runtime objects.
    public enum IndexMutObject: IndexMutWitness {
        public typealias Value = ArraySlice<Held>
        public typealias Idx = Swift.UInt
        public typealias Lent = Held
        public typealias Bound0 = IndexPosition

        public static func indexMut(
            _ value: MutRef<ArraySlice<Held>>, _ index: Swift.UInt, at location: Location
        ) throws(Panic) -> Held {
            let position = try Bounds.checked(index, value.value.count, at: location)
            return value.value[value.value.startIndex + position]
        }
    }
}
