// `IntoIterator` as a witness, the standard library's impls of it, and the iterators the
// standard library's adapters hold that generic code hands them: one a bound steps, owned and
// dropped with what drops it.

/// `IntoIterator` of `Value`: what `into_iter` makes, `IntoIter`, is stepped by `IntoIterBound0`,
/// its impl of `Iterator`, gives `Item`s, and is dropped by `_dropIntoIter`, which generic code
/// that owns one drops it with.
public protocol IntoIteratorWitness {
    associatedtype Value
    associatedtype Item
    associatedtype IntoIter
    associatedtype IntoIterBound0: IteratorWitness
        where IntoIterBound0.Value == IntoIter, IntoIterBound0.Item == Item
    static func intoIter(_ value: Value) throws(Panic) -> IntoIter
    static func _dropIntoIter(_ iterator: IntoIter) throws(Panic)
    /// Drops an iterable taken by value and never made into its iterator, which generic code
    /// over the bound drops through it: what that iterator would own.
    static func _dropValue(_ iterable: Value) throws(Panic)
}

/// The glue of an iterable generic code takes by value, which drops through its bound's witness.
public enum IntoIteratedGlue<Witness: IntoIteratorWitness>: DropGlue {
    public static func drop(_ value: Witness.Value) throws(Panic) {
        try Witness._dropValue(value)
    }
}

/// The glue of the iterator an iterable witness makes.
public enum IntoIteratorGlue<Witness: IntoIteratorWitness>: DropGlue {
    public static func drop(_ value: Witness.IntoIter) throws(Panic) {
        try Witness._dropIntoIter(value)
    }
}

/// What `into_iter` makes of a collection of the standard library's is one of the runtime's
/// iterators, which drops what it still holds.
extension IntoIteratorWitness where IntoIter: Iter<Item> {
    public static func _dropIntoIter(_ iterator: IntoIter) throws(Panic) { try iterator.drop() }
}

/// `impl<I: Iterator> IntoIterator for I` of a standard iterator: the iterator itself, stepped by
/// `Stepping`, and dropped by its own `drop`.
public enum Iterable<Stepping: IteratorWitness>: IntoIteratorWitness
where Stepping.Value: Iter<Stepping.Item> {
    public typealias Value = Stepping.Value
    public typealias Item = Stepping.Item
    public typealias IntoIter = Stepping.Value
    public typealias IntoIterBound0 = Stepping

    @inlinable
    public static func intoIter(_ value: Stepping.Value) throws(Panic) -> Stepping.Value { value }

    public static func _dropIntoIter(_ iterator: Stepping.Value) throws(Panic) { try iterator.drop() }

    public static func _dropValue(_ iterable: Stepping.Value) throws(Panic) { try iterable.drop() }
}

/// `impl<I: Iterator> IntoIterator for I` of an iterator of the program's, or one a bound hands
/// in: the iterator itself, stepped by its impl, `Stepping`, and dropped by its glue, `Glue`.
public enum GluedIterable<Stepping: IteratorWitness, Glue: DropGlue>: IntoIteratorWitness
where Glue.Value == Stepping.Value {
    public typealias Value = Stepping.Value
    public typealias Item = Stepping.Item
    public typealias IntoIter = Stepping.Value
    public typealias IntoIterBound0 = Stepping

    @inlinable
    public static func intoIter(_ value: Stepping.Value) throws(Panic) -> Stepping.Value { value }

    public static func _dropIntoIter(_ iterator: Stepping.Value) throws(Panic) { try Glue.drop(iterator) }

    public static func _dropValue(_ iterable: Stepping.Value) throws(Panic) { try Glue.drop(iterable) }
}

extension Vec {
    /// `IntoIterator` of a vector: its elements given up, which the standard library reads one
    /// after another.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = Vec<Held>
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: Vec<Held>) throws(Panic) -> Elements<Held> {
            Elements(value.elements, .sequential)
        }

        /// Its elements have no glue.
        public static func _dropValue(_ iterable: Vec<Held>) throws(Panic) {}
    }

    /// `IntoIterator` of a vector of `Copy` elements, which the standard library may read by
    /// position where it is not coerced.
    public enum IntoIteratorCopy: IntoIteratorWitness {
        public typealias Value = Vec<Held>
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: Vec<Held>) throws(Panic) -> Elements<Held> {
            Elements(value.elements, .positional)
        }

        /// Its elements have no glue.
        public static func _dropValue(_ iterable: Vec<Held>) throws(Panic) {}
    }

    /// `IntoIterator` of a vector whose elements have glue: what remains is dropped when its
    /// `IntoIter` is dropped by generic code.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == Held {
        public typealias Value = Vec<Held>
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: Vec<Held>) throws(Panic) -> Elements<Held> {
            Elements(value.elements, .sequential).dropping { (element: Held) throws(Panic) in
                try Glue.drop(element)
            }
        }

        /// Each element, in order, as the vector's drop drops them.
        public static func _dropValue(_ iterable: Vec<Held>) throws(Panic) {
            try Panics.dropAll(iterable.elements, Glue.drop)
        }
    }
}

extension Arrays {
    /// `IntoIterator` of an array: its elements given up, read one after another.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = [Held]
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: [Held]) throws(Panic) -> Elements<Held> {
            Elements(value, .sequential)
        }

        /// Its elements have no glue.
        public static func _dropValue(_ iterable: [Held]) throws(Panic) {}
    }

    /// `IntoIterator` of an array of `Copy` elements, read by position where it is not coerced.
    public enum IntoIteratorCopy: IntoIteratorWitness {
        public typealias Value = [Held]
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: [Held]) throws(Panic) -> Elements<Held> {
            Elements(value, .positional)
        }

        /// Its elements have no glue.
        public static func _dropValue(_ iterable: [Held]) throws(Panic) {}
    }

    /// `IntoIterator` of an array whose elements have glue: what remains is dropped when its
    /// `IntoIter` is dropped by generic code.
    public enum IntoIteratorDropping<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == Held {
        public typealias Value = [Held]
        public typealias Item = Held
        public typealias IntoIter = Elements<Held>
        public typealias IntoIterBound0 = IteratingAs<Held, Elements<Held>>

        public static func intoIter(_ value: [Held]) throws(Panic) -> Elements<Held> {
            Elements(value, .sequential).dropping { (element: Held) throws(Panic) in
                try Glue.drop(element)
            }
        }

        /// Each element, in order, as the array's drop drops them.
        public static func _dropValue(_ iterable: [Held]) throws(Panic) {
            try Panics.dropAll(iterable, Glue.drop)
        }
    }
}

