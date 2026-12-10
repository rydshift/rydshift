extension LinkedList {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = LinkedList<Held>

        public static func fmt(_ value: LinkedList<Held>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, value.elements, Element.self)
        }
    }

    /// As long, and each element equal to the one opposite, as `iter().eq` compares them.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = LinkedList<Held>
        public typealias Other = LinkedList<Element.Other>

        public static func eq(_ value: LinkedList<Held>, _ other: LinkedList<Element.Other>, at location: Location)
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
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness where Element.Value == Held {
        public typealias Value = LinkedList<Held>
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
    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == Held {
        public typealias Value = LinkedList<Held>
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
    where Element.Value == Held, Glue.Value == Held {
        public typealias Value = LinkedList<Held>

        static func extended(_ list: LinkedList<Held>, _ values: [Held]) throws(Panic) {
            do throws(Panic) {
                for value in values {
                    list.pushBack(try Element.clone(value, at: StdLocations.current.collections.clonedIteratorElement))
                }
            } catch {
                Panics.unwinding(error) { () throws(Panic) in try list.drop(Glue.drop) }
                throw error
            }
        }

        public static func clone(_ value: LinkedList<Held>, at location: Location) throws(Panic) -> LinkedList<Held> {
            let list = LinkedList<Held>()
            try extended(list, value.elements)
            return list
        }

        public static func cloneFrom(_ value: inout LinkedList<Held>, _ source: LinkedList<Held>, at location: Location)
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
            var rest: [Held] = []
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
    public enum Hash<Element: HashWitness>: HashWitness where Element.Value == Held {
        public typealias Value = LinkedList<Held>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: LinkedList<Held>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeLengthPrefix(state, value.len)
            for element in value.elements { try Element.hash(element, state, hashing) }
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = LinkedList<Held>

        public static func `default`() throws(Panic) -> LinkedList<Held> { LinkedList<Held>() }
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
        public typealias Value = LinkedList<Held>
        public typealias Item = Held

        public static func extend<Iterable, Witness0: IntoIteratorWitness>(
            _ value: MutRef<LinkedList<Held>>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Held {
            try value.value.extend(try madeIterator(iterable, witness0))
        }
    }

    /// `FromIterator<T>`: an empty list extended; what the iterator panics in leaves dropped
    /// front to back by `Glue`.
    public enum FromIterator<Glue: DropGlue>: FromIteratorWitness where Glue.Value == Held {
        public typealias Value = LinkedList<Held>
        public typealias Item = Held

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(_ iterable: Iterable, _ witness0: Witness0.Type, at location: Location)
            throws(Panic) -> LinkedList<Held> where Witness0.Value == Iterable, Witness0.Item == Held
        {
            try LinkedList<Held>.gathered(try madeIterator(iterable, witness0), Glue.drop)
        }
    }

    /// `IntoIterator` of a list.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = LinkedList<Held>
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: LinkedList<Held>) throws(Panic) -> Elements<Held> { value.intoIter() }

        public static func _dropValue(_ iterable: LinkedList<Held>) throws(Panic) {}
    }

    /// `IntoIterator` of a list whose remaining elements need drop glue.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == Held {
        public typealias Value = LinkedList<Held>
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: LinkedList<Held>) throws(Panic) -> Elements<Held> {
            value.intoIter().dropping { (element: Held) throws(Panic) in try Glue.drop(element) }
        }

        public static func _dropValue(_ iterable: LinkedList<Held>) throws(Panic) {
            try iterable.clear(Glue.drop)
        }
    }

    /// `impl IntoIterator for &LinkedList<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = LinkedList<Held>
        public typealias Item = Held
        public typealias IntoIter = Iter<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Iter<Held>>

        public static func intoIter(_ value: LinkedList<Held>) throws(Panic) -> Iter<Held> { value.iter() }

        public static func _dropValue(_ iterable: LinkedList<Held>) throws(Panic) {}
    }

    /// `impl IntoIterator for &mut LinkedList<T>`.
    public enum IntoIteratorMut: IntoIteratorWitness {
        public typealias Value = LinkedList<Held>
        public typealias Item = MutRef<Held>
        public typealias IntoIter = Elements<MutRef<Held>>
        public typealias IntoIterBound0 = IteratingAs<MutRef<Held>, Elements<MutRef<Held>>>
        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter { value.iterMut() }
        public static func _dropValue(_ iterable: Value) throws(Panic) {}
    }
}
