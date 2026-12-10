extension BTreeMap {
    public enum Debug<Key: DebugWitness, Valued: DebugWitness>: DebugWitness where Key.Value == MapKey, Valued.Value == Payload {
        public typealias Value = BTreeMap<MapKey, Payload>

        public static func fmt(_ value: BTreeMap<MapKey, Payload>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugMap.entries(formatter, value.pairs, Key.self, Valued.self)
        }
    }

    /// Equal lengths, then each pair of one equal to the pair of the other in its place, in order.
    public enum PartialEq<Key: PartialEqWitness, Valued: PartialEqWitness>: PartialEqWitness
    where Key.Value == MapKey, Key.Other == MapKey, Valued.Value == Payload, Valued.Other == Payload {
        public typealias Value = BTreeMap<MapKey, Payload>
        public typealias Other = BTreeMap<MapKey, Payload>

        public static func eq(_ value: BTreeMap<MapKey, Payload>, _ other: BTreeMap<MapKey, Payload>, at location: Location) throws(Panic) -> Swift.Bool {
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
    where Key.Value == MapKey, Key.Other == MapKey, Valued.Value == Payload, Valued.Other == Payload {
        public typealias Value = BTreeMap<MapKey, Payload>
        public typealias Other = BTreeMap<MapKey, Payload>

        public static func partialCmp(_ value: BTreeMap<MapKey, Payload>, _ other: BTreeMap<MapKey, Payload>, at location: Location) throws(Panic) -> Ordering? {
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

    public enum Ord<Key: OrdWitness, Valued: OrdWitness>: OrdWitness where Key.Value == MapKey, Valued.Value == Payload {
        public typealias Value = BTreeMap<MapKey, Payload>
        public typealias Comparing = PartialOrd<Key.Comparing, Valued.Comparing>

        public static func cmp(_ value: BTreeMap<MapKey, Payload>, _ other: BTreeMap<MapKey, Payload>) throws(Panic) -> Ordering {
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
    public enum Hash<Key: HashWitness, Valued: HashWitness>: HashWitness where Key.Value == MapKey, Valued.Value == Payload {
        public typealias Value = BTreeMap<MapKey, Payload>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: BTreeMap<MapKey, Payload>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeLengthPrefix(state, value.len)
            for (key, held) in value.pairs {
                try Key.hash(key, state, hashing)
                try Valued.hash(held, state, hashing)
            }
        }
    }

    /// A tree of the same shape, its pairs cloned in order, key before value (`clone_subtree`).
    public enum Clone<Key: CloneWitness, Valued: CloneWitness>: CloneWitness where Key.Value == MapKey, Valued.Value == Payload {
        public typealias Value = BTreeMap<MapKey, Payload>

        public static func clone(_ value: BTreeMap<MapKey, Payload>, at location: Location) throws(Panic) -> BTreeMap<MapKey, Payload> {
            let result = value.emptied()
            guard let tree = value.root, value.length > 0 else { return result }
            result.root = try subtree(tree, value.drops)
            result.length = value.length
            return result
        }

        /// The pair at `index` of `node` cloned; a value's clone that panics drops the key's.
        static func pair(_ node: TreeNode<MapKey, Payload>, _ index: Swift.Int, _ drops: EntryDrops<MapKey, Payload>) throws(Panic) -> (MapKey, Payload) {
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
        static func subtree(_ node: TreeNode<MapKey, Payload>, _ drops: EntryDrops<MapKey, Payload>) throws(Panic) -> TreeNode<MapKey, Payload> {
            guard node.edges != nil else {
                let leaf = TreeNode<MapKey, Payload>(height: 0)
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
                    let below: TreeNode<MapKey, Payload>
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
    where Ordered.Value == MapKey, KeyGlue.Value == MapKey, ValueGlue.Value == Payload {
        public typealias Value = BTreeMap<MapKey, Payload>

        public static func `default`() throws(Panic) -> BTreeMap<MapKey, Payload> {
            BTreeMap.new(
                Ordered.self, EntryDrops(key: KeyGlue.drop, value: ValueGlue.drop))
        }
    }
}
