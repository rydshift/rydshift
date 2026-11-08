extension BTreeMap {
    public enum Debug<Key: DebugWitness, Valued: DebugWitness>: DebugWitness where Key.Value == K, Valued.Value == V {
        public typealias Value = BTreeMap<K, V>

        public static func fmt(_ value: BTreeMap<K, V>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugMap.entries(formatter, value.pairs, Key.self, Valued.self)
        }
    }

    /// Equal lengths, then each pair of one equal to the pair of the other in its place, in order.
    public enum PartialEq<Key: PartialEqWitness, Valued: PartialEqWitness>: PartialEqWitness
    where Key.Value == K, Key.Other == K, Valued.Value == V, Valued.Other == V {
        public typealias Value = BTreeMap<K, V>
        public typealias Other = BTreeMap<K, V>

        public static func eq(_ value: BTreeMap<K, V>, _ other: BTreeMap<K, V>, at location: Location) throws(Panic) -> Swift.Bool {
            if value.length != other.length { return false }
            for (left, right) in zip(value.pairs, other.pairs) {
                if !(try Key.eq(
                    left.0, right.0, at: StdLocations.current.collections.btreeMapEqElement))
                {
                    return false
                }
                if !(try Valued.eq(
                    left.1, right.1, at: StdLocations.current.collections.btreeMapEqElement))
                {
                    return false
                }
            }
            return true
        }
    }

    /// The pairs compared in order, each key then its value, as tuples are, then the lengths.
    public enum PartialOrd<Key: PartialOrdWitness, Valued: PartialOrdWitness>: PartialOrdWitness
    where Key.Value == K, Key.Other == K, Valued.Value == V, Valued.Other == V {
        public typealias Value = BTreeMap<K, V>
        public typealias Other = BTreeMap<K, V>

        public static func partialCmp(_ value: BTreeMap<K, V>, _ other: BTreeMap<K, V>, at location: Location) throws(Panic) -> Ordering? {
            let left = value.pairs
            let right = other.pairs
            for (mine, theirs) in zip(left, right) {
                let keys = try Key.partialCmp(
                    mine.0, theirs.0, at: StdLocations.current.collections.btreeMapPartialCmpKey)
                if keys != .Equal { return keys }
                let values = try Valued.partialCmp(
                    mine.1, theirs.1, at: StdLocations.current.collections.btreeMapPartialCmpValue)
                if values != .Equal { return values }
            }
            return Ordering.of(left.count, right.count)
        }
    }

    public enum Ord<Key: OrdWitness, Valued: OrdWitness>: OrdWitness where Key.Value == K, Valued.Value == V {
        public typealias Value = BTreeMap<K, V>
        public typealias Comparing = PartialOrd<Key.Comparing, Valued.Comparing>

        public static func cmp(_ value: BTreeMap<K, V>, _ other: BTreeMap<K, V>) throws(Panic) -> Ordering {
            let left = value.pairs
            let right = other.pairs
            for (mine, theirs) in zip(left, right) {
                let keys = try Key.cmp(mine.0, theirs.0)
                if keys != .Equal { return keys }
                let values = try Valued.cmp(mine.1, theirs.1)
                if values != .Equal { return values }
            }
            return Ordering.of(left.count, right.count)
        }
    }

    /// Its length, then each key and its value, in order.
    public enum Hash<Key: HashWitness, Valued: HashWitness>: HashWitness where Key.Value == K, Valued.Value == V {
        public typealias Value = BTreeMap<K, V>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: BTreeMap<K, V>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeLengthPrefix(state, value.len)
            for (key, held) in value.pairs {
                try Key.hash(key, state, hashing)
                try Valued.hash(held, state, hashing)
            }
        }
    }

    /// A tree of the same shape, its pairs cloned in order, key before value (`clone_subtree`).
    public enum Clone<Key: CloneWitness, Valued: CloneWitness>: CloneWitness where Key.Value == K, Valued.Value == V {
        public typealias Value = BTreeMap<K, V>

        public static func clone(_ value: BTreeMap<K, V>, at location: Location) throws(Panic) -> BTreeMap<K, V> {
            let result = value.emptied()
            guard let tree = value.root, value.length > 0 else { return result }
            result.root = try subtree(tree, value.drops)
            result.length = value.length
            return result
        }

        /// The pair at `index` of `node` cloned; a value's clone that panics drops the key's.
        static func pair(_ node: TreeNode<K, V>, _ index: Swift.Int, _ drops: EntryDrops<K, V>) throws(Panic) -> (K, V) {
            let key = try Key.clone(
                node.keys[index],
                at: node.height == 0
                    ? StdLocations.current.collections.btreeMapCloneLeafKey
                    : StdLocations.current.collections.btreeMapCloneInternalKey)
            do {
                return (key, try Valued.clone(
                    node.values[index],
                    at: node.height == 0
                        ? StdLocations.current.collections.btreeMapCloneLeafValue
                        : StdLocations.current.collections.btreeMapCloneInternalValue))
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try drops.dropKey(key) }
                throw panic
            }
        }

        /// A clone that panics drops what each level holds as it unwinds, the deepest first: the
        /// subtree it was building, the pair it had cloned for the level above, value then key,
        /// and that level.
        static func subtree(_ node: TreeNode<K, V>, _ drops: EntryDrops<K, V>) throws(Panic) -> TreeNode<K, V> {
            guard node.edges != nil else {
                let leaf = TreeNode<K, V>(height: 0)
                do {
                    for index in 0..<node.len {
                        let (key, held) = try pair(node, index, drops)
                        leaf.push(key, held)
                    }
                } catch let panic {
                    Panics.unwinding(panic) { () throws(Panic) in try drops.dropPairs(leaf.pairsInDropOrder()) }
                    throw panic
                }
                return leaf
            }
            let cloned = try subtree(node.child(0), drops).pushInternalLevel()
            do throws(Panic) {
                for index in 0..<node.len {
                    let (key, held) = try pair(node, index, drops)
                    let below: TreeNode<K, V>
                    do {
                        below = try subtree(node.child(index + 1), drops)
                    } catch let panic {
                        Panics.unwinding(panic) { () throws(Panic) in
                            try Panics.withCleanup({ () throws(Panic) in try drops.dropValue(held) }) {
                                () throws(Panic) in try drops.dropKey(key)
                            }
                        }
                        throw panic
                    }
                    cloned.push(key, held, below)
                }
            } catch let panic {
                Panics.unwinding(panic) { () throws(Panic) in try drops.dropPairs(cloned.pairsInDropOrder()) }
                throw panic
            }
            return cloned
        }
    }

    public enum Default<Ordered: OrdWitness, KeyGlue: DropGlue, ValueGlue: DropGlue>: DefaultWitness
    where Ordered.Value == K, KeyGlue.Value == K, ValueGlue.Value == V {
        public typealias Value = BTreeMap<K, V>

        public static func `default`() throws(Panic) -> BTreeMap<K, V> {
            BTreeMap.new(
                Ordered.self, EntryDrops(key: KeyGlue.drop, value: ValueGlue.drop))
        }
    }
}
