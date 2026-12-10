extension Option {
    /// `IntoIterator` of an option: its payload, where it has one.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = Subject?
        public typealias Item = Subject
        public typealias IntoIter = Elements<Subject>
        public typealias IntoIterBound0 = IteratingAs<Subject, Elements<Subject>>

        public static func intoIter(_ value: Subject?) throws(Panic) -> Elements<Subject> {
            Elements(optional: value)
        }

        public static func _dropValue(_ iterable: Subject?) throws(Panic) {}
    }

    /// `IntoIterator` of an option whose payload has glue: an untaken payload is dropped with it.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == Subject {
        public typealias Value = Subject?
        public typealias Item = Subject
        public typealias IntoIter = Elements<Subject>
        public typealias IntoIterBound0 = IteratingAs<Subject, Elements<Subject>>

        public static func intoIter(_ value: Subject?) throws(Panic) -> Elements<Subject> {
            Elements(optional: value).dropping { (element: Subject) throws(Panic) in try Glue.drop(element) }
        }

        public static func _dropValue(_ iterable: Subject?) throws(Panic) {
            if let payload = iterable { try Glue.drop(payload) }
        }
    }
}

extension VecDeque {
    /// `IntoIterator` of a deque, whose iterator keeps its allocation for collection reuse.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = VecDeque<Held>
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: VecDeque<Held>) throws(Panic) -> Elements<Held> {
            value.intoIter()
        }

        public static func _dropValue(_ iterable: VecDeque<Held>) throws(Panic) {}
    }

    /// `IntoIterator` of a deque whose remaining elements need drop glue.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == Held {
        public typealias Value = VecDeque<Held>
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: VecDeque<Held>) throws(Panic) -> Elements<Held> {
            value.intoIter().dropping { (element: Held) throws(Panic) in try Glue.drop(element) }
        }

        public static func _dropValue(_ iterable: VecDeque<Held>) throws(Panic) {
            try iterable.clear(Glue.drop)
        }
    }
}

extension BinaryHeap {
    public enum IntoIterator<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == Held {
        public typealias Value = BinaryHeap<Held>
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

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
        public typealias Value = BTreeMap<MapKey, Payload>
        public typealias Item = (MapKey, Payload)
        public typealias IntoIter = TreeIntoIter<(MapKey, Payload)>
        public typealias IntoIterBound0 = IteratingAs<(MapKey, Payload), TreeIntoIter<(MapKey, Payload)>>

        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter { value.intoIter() }
        public static func _dropValue(_ iterable: Value) throws(Panic) { try iterable.drop() }
    }
}

extension BTreeSet {
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = BTreeSet<Held>
        public typealias Item = Held
        public typealias IntoIter = TreeIntoIter<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, TreeIntoIter<Held>>

        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter { value.intoIter() }
        public static func _dropValue(_ iterable: Value) throws(Panic) { try iterable.drop() }
    }
}

extension HashMap {
    public enum IntoIterator<KeyGlue: DropGlue, ValueGlue: DropGlue, StateGlue: DropGlue>:
        IntoIteratorWitness
    where KeyGlue.Value == MapKey, ValueGlue.Value == Payload, StateGlue.Value == Hasher {
        public typealias Value = HashMap<MapKey, Payload, Hasher>
        public typealias Item = (MapKey, Payload)
        public typealias IntoIter = Listed<(MapKey, Payload)>
        public typealias IntoIterBound0 = IteratingAs<(MapKey, Payload), Listed<(MapKey, Payload)>>

        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            try value.intoIter(droppingState: StateGlue.drop).dropping {
                (entry: (MapKey, Payload)) throws(Panic) in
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
    where ElementGlue.Value == Held, StateGlue.Value == Hasher {
        public typealias Value = HashSet<Held, Hasher>
        public typealias Item = Held
        public typealias IntoIter = Listed<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Listed<Held>>

        public static func intoIter(_ value: Value) throws(Panic) -> IntoIter {
            try value.intoIter(droppingState: StateGlue.drop).dropping(ElementGlue.drop)
        }

        public static func _dropValue(_ iterable: Value) throws(Panic) {
            try iterable.drop(StateGlue.drop, ElementGlue.drop)
        }
    }
}
