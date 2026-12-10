// `IntoIterator` of a shared borrow of a collection: the iterator its `iter` makes, whose items
// are borrows Swift holds as the values they borrow, so neither it nor the borrow drops anything.
// An iterator Swift holds as an `Iter` of its items, not as its class, is made as that.

extension Vec {
    /// `impl IntoIterator for &Vec<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = Vec<Held>
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: Vec<Held>) throws(Panic) -> Elements<Held> {
            Elements(value.elements, .coercible)
        }

        public static func _dropValue(_ iterable: Vec<Held>) throws(Panic) {}
    }
}

extension Arrays {
    /// `impl IntoIterator for &[T; N]`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = [Held]
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: [Held]) throws(Panic) -> Elements<Held> {
            Elements(value, .coercible)
        }

        public static func _dropValue(_ iterable: [Held]) throws(Panic) {}
    }
}

extension Slices {
    /// `impl IntoIterator for &[T]`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = ArraySlice<Held>
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: ArraySlice<Held>) throws(Panic) -> Elements<Held> {
            Elements(value, .coercible)
        }

        public static func _dropValue(_ iterable: ArraySlice<Held>) throws(Panic) {}
    }
}

extension Option {
    /// `impl IntoIterator for &Option<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = Subject?
        public typealias Item = Subject
        public typealias IntoIter = Elements<Subject>
        public typealias IntoIterBound0 = IteratingAs<Subject, Elements<Subject>>

        public static func intoIter(_ value: Subject?) throws(Panic) -> Elements<Subject> {
            Elements(optional: value)
        }

        public static func _dropValue(_ iterable: Subject?) throws(Panic) {}
    }
}

extension VecDeque {
    /// `impl IntoIterator for &VecDeque<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = VecDeque<Held>
        public typealias Item = Held
        public typealias IntoIter = Iter<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Iter<Held>>

        public static func intoIter(_ value: VecDeque<Held>) throws(Panic) -> Iter<Held> { value.iter() }

        public static func _dropValue(_ iterable: VecDeque<Held>) throws(Panic) {}
    }
}

extension BinaryHeap {
    /// `impl IntoIterator for &BinaryHeap<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = BinaryHeap<Held>
        public typealias Item = Held
        public typealias IntoIter = Iter<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Iter<Held>>

        public static func intoIter(_ value: BinaryHeap<Held>) throws(Panic) -> Iter<Held> { value.iter() }

        public static func _dropValue(_ iterable: BinaryHeap<Held>) throws(Panic) {}
    }
}

extension BTreeSet {
    /// `impl IntoIterator for &BTreeSet<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = BTreeSet<Held>
        public typealias Item = Held
        public typealias IntoIter = Iter<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Iter<Held>>

        public static func intoIter(_ value: BTreeSet<Held>) throws(Panic) -> Iter<Held> { value.iter() }

        public static func _dropValue(_ iterable: BTreeSet<Held>) throws(Panic) {}
    }
}

extension HashSet {
    /// `impl IntoIterator for &HashSet<T, S>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = HashSet<Held, Hasher>
        public typealias Item = Held
        public typealias IntoIter = Iter<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Iter<Held>>

        public static func intoIter(_ value: HashSet<Held, Hasher>) throws(Panic) -> Iter<Held> { value.iter() }

        public static func _dropValue(_ iterable: HashSet<Held, Hasher>) throws(Panic) {}
    }
}

extension BTreeMap {
    /// `impl IntoIterator for &BTreeMap<K, V>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = BTreeMap<MapKey, Payload>
        public typealias Item = (MapKey, Payload)
        public typealias IntoIter = Iter<(MapKey, Payload)>
        public typealias IntoIterBound0 = IteratingAs<(MapKey, Payload), Iter<(MapKey, Payload)>>

        public static func intoIter(_ value: BTreeMap<MapKey, Payload>) throws(Panic) -> Iter<(MapKey, Payload)> {
            value.iter()
        }

        public static func _dropValue(_ iterable: BTreeMap<MapKey, Payload>) throws(Panic) {}
    }
}

extension HashMap {
    /// `impl IntoIterator for &HashMap<K, V, S>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = HashMap<MapKey, Payload, Hasher>
        public typealias Item = (MapKey, Payload)
        public typealias IntoIter = Iter<(MapKey, Payload)>
        public typealias IntoIterBound0 = IteratingAs<(MapKey, Payload), Iter<(MapKey, Payload)>>

        public static func intoIter(_ value: HashMap<MapKey, Payload, Hasher>) throws(Panic) -> Iter<(MapKey, Payload)> {
            value.iter()
        }

        public static func _dropValue(_ iterable: HashMap<MapKey, Payload, Hasher>) throws(Panic) {}
    }
}
