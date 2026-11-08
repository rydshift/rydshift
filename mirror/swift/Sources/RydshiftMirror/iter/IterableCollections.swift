extension Option {
    /// `IntoIterator` of an option: its payload, where it has one.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = T?
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: T?) throws(Panic) -> Elements<T> {
            Elements(optional: value)
        }

        public static func _dropValue(_ iterable: T?) throws(Panic) {}
    }

    /// `IntoIterator` of an option whose payload has glue: an untaken payload is dropped with it.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == T {
        public typealias Value = T?
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: T?) throws(Panic) -> Elements<T> {
            Elements(optional: value).dropping { (element: T) throws(Panic) in try Glue.drop(element) }
        }

        public static func _dropValue(_ iterable: T?) throws(Panic) {
            if let payload = iterable { try Glue.drop(payload) }
        }
    }
}

extension VecDeque {
    /// `IntoIterator` of a deque, whose iterator keeps its allocation for collection reuse.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = VecDeque<T>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: VecDeque<T>) throws(Panic) -> Elements<T> {
            value.intoIter()
        }

        public static func _dropValue(_ iterable: VecDeque<T>) throws(Panic) {}
    }

    /// `IntoIterator` of a deque whose remaining elements need drop glue.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == T {
        public typealias Value = VecDeque<T>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: VecDeque<T>) throws(Panic) -> Elements<T> {
            value.intoIter().dropping { (element: T) throws(Panic) in try Glue.drop(element) }
        }

        public static func _dropValue(_ iterable: VecDeque<T>) throws(Panic) {
            try iterable.clear(Glue.drop)
        }
    }
}

extension BinaryHeap {
    public enum IntoIterator<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == T {
        public typealias Value = BinaryHeap<T>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            value.intoIter().dropping(Glue.drop)
        }

        public static func _dropValue(_ iterable: Value) throws(Panic) {
            let values = iterable.values
            iterable.values.removeAll()
            try Panics.dropAll(values, Glue.drop)
        }
    }
}

extension BTreeMap {
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = BTreeMap<K, V>
        public typealias Item = (K, V)
        public typealias IntoIter = TreeIntoIter<(K, V)>
        public typealias IntoIterBound0 = IteratingAs<(K, V), TreeIntoIter<(K, V)>>

        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter { value.intoIter() }
        public static func _dropValue(_ iterable: Value) throws(Panic) { try iterable.drop() }
    }
}

extension BTreeSet {
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = BTreeSet<T>
        public typealias Item = T
        public typealias IntoIter = TreeIntoIter<T>
        public typealias IntoIterBound0 = IteratingAs<T, TreeIntoIter<T>>

        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter { value.intoIter() }
        public static func _dropValue(_ iterable: Value) throws(Panic) { try iterable.drop() }
    }
}

extension HashMap {
    public enum IntoIterator<KeyGlue: DropGlue, ValueGlue: DropGlue, StateGlue: DropGlue>:
        IntoIteratorWitness
    where KeyGlue.Value == K, ValueGlue.Value == V, StateGlue.Value == S {
        public typealias Value = HashMap<K, V, S>
        public typealias Item = (K, V)
        public typealias IntoIter = Listed<(K, V)>
        public typealias IntoIterBound0 = IteratingAs<(K, V), Listed<(K, V)>>

        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            try value.intoIter(droppingState: StateGlue.drop).dropping {
                (entry: (K, V)) throws(Panic) in
                try Panics.withCleanup(
                    { () throws(Panic) in try KeyGlue.drop(entry.0) },
                    { () throws(Panic) in try ValueGlue.drop(entry.1) })
            }
        }

        public static func _dropValue(_ iterable: Value) throws(Panic) {
            try iterable.drop(StateGlue.drop, KeyGlue.drop, ValueGlue.drop)
        }
    }
}

extension HashSet {
    public enum IntoIterator<ElementGlue: DropGlue, StateGlue: DropGlue>: IntoIteratorWitness
    where ElementGlue.Value == T, StateGlue.Value == S {
        public typealias Value = HashSet<T, S>
        public typealias Item = T
        public typealias IntoIter = Listed<T>
        public typealias IntoIterBound0 = IteratingAs<T, Listed<T>>

        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            try value.intoIter(droppingState: StateGlue.drop).dropping(ElementGlue.drop)
        }

        public static func _dropValue(_ iterable: Value) throws(Panic) {
            try iterable.drop(StateGlue.drop, ElementGlue.drop)
        }
    }
}
