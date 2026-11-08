// `IntoIterator` of a shared borrow of a collection: the iterator its `iter` makes, whose items
// are borrows Swift holds as the values they borrow, so neither it nor the borrow drops anything.
// An iterator Swift holds as an `Iter` of its items, not as its class, is made as that.

extension Vec {
    /// `impl IntoIterator for &Vec<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = Vec<T>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: Vec<T>) throws(Panic) -> Elements<T> {
            Elements(value.elements, .coercible)
        }

        public static func _dropValue(_ iterable: Vec<T>) throws(Panic) {}
    }
}

extension Arrays {
    /// `impl IntoIterator for &[T; N]`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = [T]
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: [T]) throws(Panic) -> Elements<T> {
            Elements(value, .coercible)
        }

        public static func _dropValue(_ iterable: [T]) throws(Panic) {}
    }
}

extension Slices {
    /// `impl IntoIterator for &[T]`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = ArraySlice<T>
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: ArraySlice<T>) throws(Panic) -> Elements<T> {
            Elements(value, .coercible)
        }

        public static func _dropValue(_ iterable: ArraySlice<T>) throws(Panic) {}
    }
}

extension Option {
    /// `impl IntoIterator for &Option<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = T?
        public typealias Item = T
        public typealias IntoIter = Elements<T>
        public typealias IntoIterBound0 = IteratingAs<T, Elements<T>>

        public static func intoIter(_ value: T?) throws(Panic) -> Elements<T> {
            Elements(optional: value)
        }

        public static func _dropValue(_ iterable: T?) throws(Panic) {}
    }
}

extension VecDeque {
    /// `impl IntoIterator for &VecDeque<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = VecDeque<T>
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = IteratingAs<T, Iter<T>>

        public static func intoIter(_ value: VecDeque<T>) throws(Panic) -> Iter<T> { value.iter() }

        public static func _dropValue(_ iterable: VecDeque<T>) throws(Panic) {}
    }
}

extension BinaryHeap {
    /// `impl IntoIterator for &BinaryHeap<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = BinaryHeap<T>
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = IteratingAs<T, Iter<T>>

        public static func intoIter(_ value: BinaryHeap<T>) throws(Panic) -> Iter<T> { value.iter() }

        public static func _dropValue(_ iterable: BinaryHeap<T>) throws(Panic) {}
    }
}

extension BTreeSet {
    /// `impl IntoIterator for &BTreeSet<T>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = BTreeSet<T>
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = IteratingAs<T, Iter<T>>

        public static func intoIter(_ value: BTreeSet<T>) throws(Panic) -> Iter<T> { value.iter() }

        public static func _dropValue(_ iterable: BTreeSet<T>) throws(Panic) {}
    }
}

extension HashSet {
    /// `impl IntoIterator for &HashSet<T, S>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = HashSet<T, S>
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = IteratingAs<T, Iter<T>>

        public static func intoIter(_ value: HashSet<T, S>) throws(Panic) -> Iter<T> { value.iter() }

        public static func _dropValue(_ iterable: HashSet<T, S>) throws(Panic) {}
    }
}

extension BTreeMap {
    /// `impl IntoIterator for &BTreeMap<K, V>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = BTreeMap<K, V>
        public typealias Item = (K, V)
        public typealias IntoIter = Iter<(K, V)>
        public typealias IntoIterBound0 = IteratingAs<(K, V), Iter<(K, V)>>

        public static func intoIter(_ value: BTreeMap<K, V>) throws(Panic) -> Iter<(K, V)> {
            value.iter()
        }

        public static func _dropValue(_ iterable: BTreeMap<K, V>) throws(Panic) {}
    }
}

extension HashMap {
    /// `impl IntoIterator for &HashMap<K, V, S>`.
    public enum IntoIteratorShared: IntoIteratorWitness {
        public typealias Value = HashMap<K, V, S>
        public typealias Item = (K, V)
        public typealias IntoIter = Iter<(K, V)>
        public typealias IntoIterBound0 = IteratingAs<(K, V), Iter<(K, V)>>

        public static func intoIter(_ value: HashMap<K, V, S>) throws(Panic) -> Iter<(K, V)> {
            value.iter()
        }

        public static func _dropValue(_ iterable: HashMap<K, V, S>) throws(Panic) {}
    }
}
