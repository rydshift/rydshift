// `Default` of the standard library's iterators: each gives nothing, made as the collection or the
// adapter it is makes one, an adapter of the defaults of the iterators it adapts.

/// The empty iterators of the standard library's collections and adapters, of `Item`s.
public enum IterDefault<Item> {
    /// What a hash table or a set lends or gives up, and what a tree lends: a listing of nothing,
    /// which knows its length.
    public enum Listing: DefaultWitness {
        public static func `default`() throws(Panic) -> Iter<Item> { Listed<Item>([]) }
    }

    /// A tree's range, which knows no length.
    public enum Ranging: DefaultWitness {
        public static func `default`() throws(Panic) -> Iter<Item> { Listed<Item>([], counted: false) }
    }

    /// What a tree set gives up.
    public enum Tree: DefaultWitness {
        public static func `default`() throws(Panic) -> Iter<Item> { TreeIntoIter<Item>([]) }
    }

    /// A deque's `Iter` and `IterMut`: two empty slices.
    public enum Deque: DefaultWitness {
        public static func `default`() throws(Panic) -> Iter<Item> {
            let iterator = Elements<Item>([], .coercible)
            iterator.dequeSplit = 0
            return iterator
        }
    }

    /// What a heap lends, which the standard library reads by position.
    public enum Lent: DefaultWitness {
        public static func `default`() throws(Panic) -> Iter<Item> { Elements<Item>([], .coercible) }
    }

    /// What a heap gives up, and what a list lends.
    public enum Sequential: DefaultWitness {
        public static func `default`() throws(Panic) -> Iter<Item> { Elements<Item>([], .sequential) }
    }

    /// A map's `IntoKeys`: the keys of no entries.
    public enum IntoKeys<Valued>: DefaultWitness {
        public static func `default`() throws(Panic) -> Iter<Item> {
            MapHalf(Listed<(Item, Valued)>([]), { (pair: (Item, Valued)) in pair.0 }, nil)
        }
    }

    /// A map's `IntoValues`: the values of no entries.
    public enum IntoValues<Keyed>: DefaultWitness {
        public static func `default`() throws(Panic) -> Iter<Item> {
            MapHalf(Listed<(Keyed, Item)>([]), { (pair: (Keyed, Item)) in pair.1 }, nil)
        }
    }

    /// `repeat_n`'s, which holds no value to give: never cloning one, it clones by nothing.
    public enum RepeatN: DefaultWitness {
        public static func `default`() throws(Panic) -> RydshiftMirror.RepeatN<Item> {
            RydshiftMirror.RepeatN<Item>(empty: ())
        }
    }

    /// `Chain` of the defaults of both.
    public enum Chain<First: DefaultWitness, Second: DefaultWitness>: DefaultWitness
    where First.Value: Iter<Item>, Second.Value: Iter<Item> {
        public static func `default`() throws(Panic) -> ChainIter<Item> {
            let first = try First.default()
            return ChainIter(first, try Second.default())
        }
    }

    public enum Rev<Adapted: DefaultWitness>: DefaultWitness where Adapted.Value: Iter<Item> {
        public static func `default`() throws(Panic) -> RevIter<Item> { RevIter(try Adapted.default()) }
    }

    /// `Fuse` of what is no `FusedIterator`, which it lets go of once it ends.
    public enum Fuse<Adapted: DefaultWitness>: DefaultWitness where Adapted.Value: Iter<Item> {
        public static func `default`() throws(Panic) -> FuseIter<Item> {
            FuseIter(try Adapted.default(), keeps: false)
        }
    }

    /// `Fuse` of a `FusedIterator`, which it keeps.
    public enum FuseFused<Adapted: DefaultWitness>: DefaultWitness where Adapted.Value: Iter<Item> {
        public static func `default`() throws(Panic) -> FuseIter<Item> {
            FuseIter(try Adapted.default(), keeps: true)
        }
    }

    public enum Copied<Adapted: DefaultWitness>: DefaultWitness where Adapted.Value: Iter<Item> {
        public static func `default`() throws(Panic) -> CopiedIter<Item> {
            CopiedIter(try Adapted.default())
        }
    }

    public enum Cloned<Adapted: DefaultWitness, Cloning: CloneWitness>: DefaultWitness
    where Adapted.Value: Iter<Item>, Cloning.Value == Item {
        public static func `default`() throws(Panic) -> ClonedIter<Item> {
            try Adapted.default().cloned(Cloning.self)
        }
    }

    /// `Enumerate` of what gives `Item`s, counting from nothing.
    public enum Enumerate<Adapted: DefaultWitness>: DefaultWitness where Adapted.Value: Iter<Item> {
        public static func `default`() throws(Panic) -> EnumerateIter<Item> {
            EnumerateIter(try Adapted.default())
        }
    }

    /// `Flatten` of what gives `Source`s, each made an iterator by `Making`: its source the
    /// default of what it flattens, which a standard iterator's is of nothing, so it holds no
    /// inner iterator of what it would make.
    public enum Flatten<Source, Adapted: DefaultWitness, Making: IntoIteratorWitness>: DefaultWitness
    where Adapted.Value: Iter<Source>, Making.Value == Source, Making.Item == Item, Making.IntoIter: Iter<Item> {
        public static func `default`() throws(Panic) -> Iter<Item> {
            FlattenIter(
                try Adapted.default(), { (made: Source) throws(Panic) -> Iter<Item> in try Making.intoIter(made) },
                .many, keeps: false)
        }
    }

    /// The same of a `FusedIterator`, which its fuse keeps.
    public enum FlattenFused<Source, Adapted: DefaultWitness, Making: IntoIteratorWitness>: DefaultWitness
    where Adapted.Value: Iter<Source>, Making.Value == Source, Making.Item == Item, Making.IntoIter: Iter<Item> {
        public static func `default`() throws(Panic) -> Iter<Item> {
            FlattenIter(
                try Adapted.default(), { (made: Source) throws(Panic) -> Iter<Item> in try Making.intoIter(made) },
                .many, keeps: true)
        }
    }
}
