/// The standard library's impls for `[T; N]`, which Swift holds as an `Array` of `N` elements.
public enum Arrays<Held> {
    /// `Default` of an array: each element's default in order, as the array expression Rust's is
    /// makes them, which drops those already made, last first, if a later one panics.
    public enum Default<
        Element: DefaultWitness, Glue: DropGlue, Length: ConstValue
    >: DefaultWitness where Element.Value == Held, Glue.Value == Held, Length.Value == Swift.UInt {
        public typealias Value = [Held]

        public static func `default`() throws(Panic) -> [Held] {
            var made: [Held] = []
            made.reserveCapacity(Swift.Int(clamping: Length.value()))
            do {
                for _ in 0..<Length.value() { made.append(try Element.default()) }
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in
                    try Panics.dropAll(made.reversed(), Glue.drop)
                }
                throw panic
            }
            return made
        }
    }

    /// `Default` of `[T; 0]`, which Rust asks of no element.
    public enum DefaultEmpty: DefaultWitness {
        public typealias Value = [Held]

        public static func `default`() throws(Panic) -> [Held] { [] }
    }

    /// A list of its elements' `Debug`.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = [Held]

        public static func fmt(_ value: [Held], _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, value, Element.self)
        }
    }

    public enum Clone<Element: CloneWitness>: CloneWitness where Element.Value == Held {
        public typealias Value = [Held]

        public static func clone(_ value: [Held], at location: Location) throws(Panic) -> [Held] {
            var elements: [Held] = []
            elements.reserveCapacity(value.count)
            for element in value {
                elements.append(try Element.clone(
                    element, at: StdLocations.current.slices.arrayCloneElement))
            }
            return elements
        }

        /// Rust's, `clone_from_slice`: each element cloned from the source's in place.
        public static func cloneFrom(_ value: inout [Held], _ source: [Held], at location: Location) throws(Panic) {
            for (index, from) in source.enumerated() {
                try Element.cloneFrom(&value[index], from, at: StdLocations.current.library.arrayCloneFromElement)
            }
        }
    }

    /// `Clone` of an array of elements that are `Copy`, which the library's specializations copy
    /// without their `clone`.
    public enum CloneCopies<Element: CloneWitness>: CloneWitness where Element.Value == Held {
        public typealias Value = [Held]

        public static func clone(_ value: [Held], at location: Location) throws(Panic) -> [Held] { value }

        public static func cloneFrom(_ value: inout [Held], _ source: [Held], at location: Location) throws(Panic) {
            value = source
        }
    }

    public enum Copy<Element: CopyWitness>: CopyWitness where Element.Value == Held {
        public typealias Value = [Held]

        public static func copy(_ value: [Held]) -> [Held] {
            value.map { (element: Held) -> Held in Element.copy(element) }
        }
    }

    /// No element unequal to the other's at its position, as Rust's slices compare by each
    /// element's `ne`.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = [Held]
        public typealias Other = [Element.Other]

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value, other, Element.self)
        }
    }

    /// An array against a slice: unequal to one of another length.
    public enum PartialEqSlice<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = [Held]
        public typealias Other = ArraySlice<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value, other, Element.self)
        }
    }

    /// An array against a vector.
    public enum PartialEqVec<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = [Held]
        public typealias Other = Vec<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value, other.elements, Element.self)
        }
    }
}

extension Arrays {
    /// `PartialOrd` of arrays, each comparison the slices' own.
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness
    where Element.Value == Held, Element.Other == Held {
        public typealias Value = [Held]
        public typealias Other = [Held]
        typealias Sliced = Slices<Held>.PartialOrd<Element>

        public static func partialCmp(_ value: [Held], _ other: [Held], at location: Location) throws(Panic) -> Ordering? {
            try Sliced.partialCmp(value[...], other[...], at: location)
        }

        public static func chainingLess(_ value: [Held], _ other: [Held]) throws(Panic) -> Swift.Bool? {
            try Sliced.chainingLess(value[...], other[...])
        }

        public static func chainingGreater(_ value: [Held], _ other: [Held]) throws(Panic) -> Swift.Bool? {
            try Sliced.chainingGreater(value[...], other[...])
        }

        public static func lt(_ value: [Held], _ other: [Held], at location: Location) throws(Panic) -> Swift.Bool {
            try Sliced.lt(value[...], other[...], at: location)
        }

        public static func le(_ value: [Held], _ other: [Held], at location: Location) throws(Panic) -> Swift.Bool {
            try Sliced.le(value[...], other[...], at: location)
        }

        public static func gt(_ value: [Held], _ other: [Held], at location: Location) throws(Panic) -> Swift.Bool {
            try Sliced.gt(value[...], other[...], at: location)
        }

        public static func ge(_ value: [Held], _ other: [Held], at location: Location) throws(Panic) -> Swift.Bool {
            try Sliced.ge(value[...], other[...], at: location)
        }
    }

    /// `Ord` of arrays: the slices' `cmp`, and every other method Rust's default of it.
    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == Held {
        public typealias Value = [Held]
        public typealias Comparing = PartialOrd<Element.Comparing>

        public static func cmp(_ value: [Held], _ other: [Held]) throws(Panic) -> Ordering {
            try Slices<Held>.Ord<Element>.cmp(value[...], other[...])
        }
    }
}

extension Arrays {
    /// `array::map`: input elements move into `map` in order. A panic drops the outputs already
    /// made, then the input elements not yet moved, as the destination and source guards unwind.
    public static func map<Mapped>(
        _ values: [Held], _ mapper: (Held) throws(Panic) -> Mapped,
        _ dropInput: ((Held) throws(Panic) -> Void)? = nil,
        _ dropOutput: ((Mapped) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> [Mapped] {
        var made: [Mapped] = []
        made.reserveCapacity(values.count)
        var position = 0
        while position < values.count {
            do throws(Panic) {
                made.append(try mapper(values[position]))
            } catch let panic {
                let outputs = made
                let remaining = Swift.Array(values[(position + 1)...])
                Panics.unwinding(panic) { () throws(Panic) in
                    try Panics.withCleanup({ () throws(Panic) in
                        if let dropOutput { try Panics.dropAll(outputs, dropOutput) }
                    }) { () throws(Panic) in
                        if let dropInput { try Panics.dropAll(remaining, dropInput) }
                    }
                }
                throw panic
            }
            position += 1
        }
        return made
    }

    /// `array::from_fn`: `make` called at each index from zero, in order. `dropping` is the
    /// elements' glue, where they have any: a call that panics drops the elements made before it,
    /// in order, as the guard of `from_fn` does.
    public static func fromFn(
        _ count: Swift.UInt, _ make: (Swift.UInt) throws(Panic) -> Held,
        _ dropping: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> [Held] {
        var made: [Held] = []
        made.reserveCapacity(Swift.Int(clamping: count))
        var index: Swift.UInt = 0
        while index < count {
            do {
                made.append(try make(index))
            } catch let panic {
                if let dropping {
                    let left = made
                    Panics.unwinding(panic) { () throws(Panic) in try Panics.dropAll(left, dropping) }
                }
                throw panic
            }
            index += 1
        }
        return made
    }
}
