// The standard library's `Extend` of its collections, of text and of `()`, as generic code is
// handed them: each takes the iterator `into_iter` makes and drops it once it is done. An impl of
// `Extend<&T>` for `Copy` elements is the same witness, as Swift holds a borrow as its value.

extension VecDeque {
    public enum Extend: ExtendWitness {
        public typealias Value = VecDeque<T>
        public typealias A = T

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<VecDeque<T>>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == T {
            try value.value.extend(try madeIterator(iterable, witness0))
        }

        public static func extendReserve(_ value: MutRef<VecDeque<T>>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
            try value.value.reserve(additional)
        }
    }
}

extension BinaryHeap {
    public enum Extend: ExtendWitness {
        public typealias Value = BinaryHeap<T>
        public typealias A = T

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<BinaryHeap<T>>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == T {
            try value.value.extend(try madeIterator(iterable, witness0))
        }

        public static func extendReserve(_ value: MutRef<BinaryHeap<T>>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
            try value.value.reserve(additional)
        }
    }
}

extension BTreeSet {
    public enum Extend: ExtendWitness {
        public typealias Value = BTreeSet<T>
        public typealias A = T

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<BTreeSet<T>>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == T {
            try value.value.extend(try madeIterator(iterable, witness0))
        }
    }
}

extension BTreeMap {
    public enum Extend: ExtendWitness {
        public typealias Value = BTreeMap<K, V>
        public typealias A = (K, V)

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<BTreeMap<K, V>>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == (K, V) {
            try value.value.extend(try madeIterator(iterable, witness0))
        }
    }
}

extension HashSet {
    /// Drops a value equal to one the set holds by `Glue`.
    public enum Extend<Glue: DropGlue>: ExtendWitness where Glue.Value == T {
        public typealias Value = HashSet<T, S>
        public typealias A = T

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<HashSet<T, S>>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == T {
            try value.value.extend(
                try madeIterator(iterable, witness0), EntryDrops(key: Glue.drop, value: nil))
        }

        public static func extendReserve(_ value: MutRef<HashSet<T, S>>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
            try value.value.extendReserve(additional, EntryDrops(key: Glue.drop, value: nil))
        }
    }
}

extension HashMap {
    /// Drops a key the map holds already, and the value it replaces, by their glues.
    public enum Extend<KeyGlue: DropGlue, ValueGlue: DropGlue>: ExtendWitness
    where KeyGlue.Value == K, ValueGlue.Value == V {
        public typealias Value = HashMap<K, V, S>
        public typealias A = (K, V)

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<HashMap<K, V, S>>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == (K, V) {
            try value.value.extend(
                try madeIterator(iterable, witness0),
                EntryDrops(key: KeyGlue.drop, value: ValueGlue.drop))
        }

        public static func extendReserve(_ value: MutRef<HashMap<K, V, S>>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
            try value.value.extendReserve(additional, EntryDrops(key: KeyGlue.drop, value: ValueGlue.drop))
        }
    }
}

extension RustString {
    // Each `Extend` of a string: a `for_each` of what it is handed, which each impl calls at a
    // site of its own, characters after the hint reserves for them.
    public func extendChars(_ items: Iter<Unicode.Scalar>) throws(Panic) {
        try items.owning { () throws(Panic) in
            try reserve(try items.sizeHint(at: StdLocations.current.iterators.stringExtendSizeHint).0)
            try items.forEach({ (character: Unicode.Scalar) throws(Panic) in try push(character) },
                at: StdLocations.current.iterators.stringExtendCharsForEach)
        }
        try items.drop()
    }

    public func extendStrs(_ items: Iter<Str>) throws(Panic) {
        try items.owning { () throws(Panic) in
            try items.forEach({ (part: Str) throws(Panic) in try pushStr(part) },
                at: StdLocations.current.iterators.stringExtendStrsForEach)
        }
        try items.drop()
    }

    /// `Extend<&str>` of an array of them handed by value, which reserves for all of them at once,
    /// their lengths summed short of overflowing.
    public func extendStrArray(_ items: [Str]) throws(Panic) {
        var additional: Swift.UInt = 0
        for item in items {
            let (sum, overflowed) = additional.addingReportingOverflow(Swift.UInt(item.bytes.count))
            additional = overflowed ? Swift.UInt.max : sum
        }
        try reserve(additional)
        for item in items { try pushStr(item) }
    }

    public func extendStrings(_ items: Iter<RustString>) throws(Panic) {
        try items.owning { () throws(Panic) in
            try items.forEach({ (part: RustString) throws(Panic) in try pushStr(part.str) },
                at: StdLocations.current.iterators.stringExtendStringsForEach)
        }
        try items.drop()
    }

    public func extendBoxes(_ items: Iter<Box<Str>>) throws(Panic) {
        try items.owning { () throws(Panic) in
            try items.forEach({ (part: Box<Str>) throws(Panic) in try pushStr(part.value) },
                at: StdLocations.current.iterators.stringExtendBoxesForEach)
        }
        try items.drop()
    }

    public func extendCows(_ items: Iter<Cow<Str, RustString>>) throws(Panic) {
        try items.owning { () throws(Panic) in
            try items.forEach({ (part: Cow<Str, RustString>) throws(Panic) in
                switch part {
                case .Borrowed(let borrowed): try pushStr(borrowed)
                case .Owned(let owned): try pushStr(owned.str)
                }
            }, at: StdLocations.current.iterators.stringExtendCowsForEach)
        }
        try items.drop()
    }

    /// `Extend<char>` and `Extend<&char>`: room for the iterator's lower bound, then each pushed.
    public enum ExtendChars: ExtendWitness {
        public typealias Value = RustString
        public typealias A = Unicode.Scalar

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<RustString>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == Unicode.Scalar {
            try value.value.extendChars(try madeIterator(iterable, witness0))
        }

        public static func extendReserve(_ value: MutRef<RustString>, _ additional: Swift.UInt, at location: Location) throws(Panic) {
            try value.value.reserve(additional)
        }
    }

    /// `Extend<&str>`: each pushed.
    public enum ExtendStrs: ExtendWitness {
        public typealias Value = RustString
        public typealias A = Str

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<RustString>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == Str {
            try value.value.extendStrs(try madeIterator(iterable, witness0))
        }
    }

    /// `Extend<String>`: each pushed.
    public enum ExtendStrings: ExtendWitness {
        public typealias Value = RustString
        public typealias A = RustString

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<RustString>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == RustString {
            try value.value.extendStrings(try madeIterator(iterable, witness0))
        }
    }

    /// `Extend<Box<str>>`: each box's text pushed.
    public enum ExtendBoxes: ExtendWitness {
        public typealias Value = RustString
        public typealias A = Box<Str>

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<RustString>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == Box<Str> {
            try value.value.extendBoxes(try madeIterator(iterable, witness0))
        }
    }

    /// `Extend<Cow<str>>`: each borrowed or owned piece pushed.
    public enum ExtendCows: ExtendWitness {
        public typealias Value = RustString
        public typealias A = Cow<Str, RustString>

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<RustString>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == Cow<Str, RustString> {
            try value.value.extendCows(try madeIterator(iterable, witness0))
        }
    }
}

extension Unit {
    /// `Extend<()>` of `()`: each item taken and nothing kept.
    public enum Extend: ExtendWitness {
        public typealias Value = Void
        public typealias A = Void

        public static func extend<I, Witness0: IntoIteratorWitness>(
            _ value: MutRef<Void>, _ iterable: I, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == I, Witness0.Item == Void {
            let items = try madeIterator(iterable, witness0)
            try items.owning { () throws(Panic) in
                try items.forEach({ (_: Void) throws(Panic) in }, at: StdLocations.current.iterators.unitExtendForEach)
            }
            try items.drop()
        }
    }
}
