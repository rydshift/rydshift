extension LinkedList {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = LinkedList<T>

        public static func fmt(_ value: LinkedList<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, value.elements, Element.self)
        }
    }

    /// As long, and each element equal to the one opposite, as `iter().eq` compares them.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = LinkedList<T>
        public typealias Other = LinkedList<Element.Other>

        public static func eq(_ value: LinkedList<T>, _ other: LinkedList<Element.Other>, at location: Location)
            throws(Panic) -> Swift.Bool
        {
            guard value.len == other.len else { return false }
            for (left, right) in zip(value.elements, other.elements) {
                if !(try Element.eq(left, right, at: StdLocations.current.iterators.iteratorEqItem)) { return false }
            }
            return true
        }
    }

    /// The first pair that is not equal decides, then the shorter list is less, as
    /// `iter().partial_cmp`.
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness where Element.Value == T {
        public typealias Value = LinkedList<T>
        public typealias Other = LinkedList<Element.Other>

        public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            let left = value.elements
            let right = other.elements
            for index in 0..<Swift.min(left.count, right.count) {
                let order = try Element.partialCmp(
                    left[index], right[index], at: StdLocations.current.iterators.iteratorPartialCmpItem)
                if order != .Equal { return order }
            }
            return left.count < right.count ? .Less : left.count > right.count ? .Greater : .Equal
        }
    }

    /// As `iter().cmp`: the first pair that is not equal decides, then the shorter list is less.
    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == T {
        public typealias Value = LinkedList<T>
        public typealias Comparing = PartialOrd<Element.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            let left = value.elements
            let right = other.elements
            for index in 0..<Swift.min(left.count, right.count) {
                let order = try Element.cmp(left[index], right[index])
                if order != .Equal { return order }
            }
            return left.count < right.count ? .Less : left.count > right.count ? .Greater : .Equal
        }
    }

    /// `clone`: a new list extended by each element's clone; a clone that panics drops the clones
    /// made before it, front to back. `clone_from`: each element cloned from the one opposite in
    /// place, the list cut back from its end to the source's length, then extended.
    public enum Clone<Element: CloneWitness, Glue: DropGlue>: CloneWitness
    where Element.Value == T, Glue.Value == T {
        public typealias Value = LinkedList<T>

        static func extended(_ list: LinkedList<T>, _ values: [T]) throws(Panic) {
            do throws(Panic) {
                for value in values {
                    list.pushBack(try Element.clone(value, at: StdLocations.current.collections.clonedIteratorElement))
                }
            } catch {
                Panics.unwinding(error) { () throws(Panic) in try list.drop(Glue.drop) }
                throw error
            }
        }

        public static func clone(_ value: LinkedList<T>, at location: Location) throws(Panic) -> LinkedList<T> {
            let list = LinkedList<T>()
            try extended(list, value.elements)
            return list
        }

        public static func cloneFrom(_ value: inout LinkedList<T>, _ source: LinkedList<T>, at location: Location)
            throws(Panic)
        {
            let list = value
            // What it holds past the source's length is split off first and dropped front to
            // back, as the list Rust splits off is.
            if list.len > source.len {
                try list.splitOff(source.len).drop(Glue.drop)
            }
            var node = list.head
            var from = source.head
            while let held = node, let opposite = from {
                try Element.cloneFrom(
                    &held.element, opposite.element, at: StdLocations.current.collections.linkedListCloneFromElement)
                node = held.next
                from = opposite.next
            }
            var rest: [T] = []
            while let opposite = from {
                rest.append(opposite.element)
                from = opposite.next
            }
            for element in rest {
                list.pushBack(try Element.clone(element, at: StdLocations.current.collections.clonedIteratorElement))
            }
        }
    }

    /// Its length as a length prefix, then each element.
    public enum Hash<Element: HashWitness>: HashWitness where Element.Value == T {
        public typealias Value = LinkedList<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: LinkedList<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeLengthPrefix(state, value.len)
            for element in value.elements { try Element.hash(element, state, hashing) }
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = LinkedList<T>

        public static func `default`() throws(Panic) -> LinkedList<T> { LinkedList<T>() }
    }
}

extension Elements {
    /// A list's `Iter(list, len)`: what is left as a list, then how much.
    public enum ListIterDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try listed("Iter", value, formatter, counted: true)
        }

        static func listed(_ name: Swift.String, _ value: Value, _ formatter: Formatter, counted: Swift.Bool)
            throws(Panic) -> FmtResult
        {
            let left = value.elements[value.front..<value.back]
            let tuple = try DebugTuple(formatter, Str(bytes: Array(name.utf8)[...]))
            try tuple.field(debugValue(left, Slices<Item>.Debug<Element>.self))
            if counted { try tuple.field(debugValue(Swift.UInt(left.count), Integer<Swift.UInt>.Debug.self)) }
            return try tuple.finish()
        }
    }

    /// A list's `IterMut(list, len)`.
    public enum ListIterMutDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try ListIterDebug<Element>.listed("IterMut", value, formatter, counted: true)
        }
    }

    /// A list's `IntoIter(list)`: what is left as a list.
    public enum ListIntoIterDebug<Element: DebugWitness>: DebugWitness where Element.Value == Item {
        public typealias Value = Elements<Item>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try ListIterDebug<Element>.listed("IntoIter", value, formatter, counted: false)
        }
    }
}

extension LinkedList {
    /// `Extend<T>`: each item pushed at the back.
    public enum Extend: ExtendWitness {
        public typealias Value = LinkedList<T>
        public typealias A = T

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<LinkedList<T>>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == T {
            try value.value.extend(try madeIterator(iterable, witness0))
        }
    }

    /// `FromIterator<T>`: an empty list extended; what the iterator panics in leaves dropped
    /// front to back by `Glue`.
    public enum FromIterator<Glue: DropGlue>: FromIteratorWitness where Glue.Value == T {
        public typealias Value = LinkedList<T>
        public typealias A = T

        public static func fromIter<I, Witness0: IntoIteratorWitness>(_ iterable: I, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> LinkedList<T> where Witness0.Value == I, Witness0.Item == T
        {
            try LinkedList<T>.gathered(try madeIterator(iterable, witness0), Glue.drop)
        }
    }

    /// `IntoIterator` of a list.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = LinkedList<T>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: LinkedList<T>) throws(Panic) -> Elements<T> { value.intoIter() }

        public static func _dropValue(_ iterable: LinkedList<T>) throws(Panic) {}
    }

    /// `IntoIterator` of a list whose remaining elements need drop glue.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == T {
        public typealias Value = LinkedList<T>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: LinkedList<T>) throws(Panic) -> Elements<T> {
            value.intoIter().dropping { (element: T) throws(Panic) in try Glue.drop(element) }
        }

        public static func _dropValue(_ iterable: LinkedList<T>) throws(Panic) {
            try iterable.clear(Glue.drop)
        }
    }

    /// `impl IntoIterator for &LinkedList<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = LinkedList<T>
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = IteratingAs<T, Iter<T>>

        public static func intoIter(_ value: LinkedList<T>) throws(Panic) -> Iter<T> { value.iter() }

        public static func _dropValue(_ iterable: LinkedList<T>) throws(Panic) {}
    }

    /// `impl IntoIterator for &mut LinkedList<T>`.
    public enum IntoIteratorMut: IntoIteratorWitness {
        public typealias Value = LinkedList<T>
        public typealias Item = MutRef<T>
        public typealias IntoIter = Elements<MutRef<T>>
        public typealias IntoIterBound0 = IteratingAs<MutRef<T>, Elements<MutRef<T>>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter { value.iterMut() }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}
