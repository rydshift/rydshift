/// A borrowed set operation cloned and gathered into the owned set its operator returns.
private func gatheredSet<Element, Set, Cloning: CloneWitness, Gathering: FromIteratorWitness>(
    _ values: Iter<Element>, _: Cloning.Type, _: Gathering.Type
) throws(Panic) -> Set
where Cloning.Value == Element, Gathering.Value == Set, Gathering.A == Element {
    let cloned = values.cloned(Cloning.self)
    return try Gathering.fromIter(
        cloned, Iterable<IteratingAs<Element, ClonedIter<Element>>>.self, at: StdLocations.current.iterators.collectFromIter)
}

extension HashSet {
    public enum BitAnd<Cloning: CloneWitness, Gathering: FromIteratorWitness>: BitAndWitness
    where Cloning.Value == T, Gathering.Value == HashSet<T, S>, Gathering.A == T {
        public typealias Value = HashSet<T, S>
        public typealias Rhs = HashSet<T, S>
        public typealias Output = HashSet<T, S>

        public static func bitand(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
            try gatheredSet(value.intersection(rhs), Cloning.self, Gathering.self)
        }
    }

    public enum BitOr<Cloning: CloneWitness, Gathering: FromIteratorWitness>: BitOrWitness
    where Cloning.Value == T, Gathering.Value == HashSet<T, S>, Gathering.A == T {
        public typealias Value = HashSet<T, S>
        public typealias Rhs = HashSet<T, S>
        public typealias Output = HashSet<T, S>

        public static func bitor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
            try gatheredSet(value.union(rhs), Cloning.self, Gathering.self)
        }
    }

    public enum BitXor<Cloning: CloneWitness, Gathering: FromIteratorWitness>: BitXorWitness
    where Cloning.Value == T, Gathering.Value == HashSet<T, S>, Gathering.A == T {
        public typealias Value = HashSet<T, S>
        public typealias Rhs = HashSet<T, S>
        public typealias Output = HashSet<T, S>

        public static func bitxor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
            try gatheredSet(value.symmetricDifference(rhs), Cloning.self, Gathering.self)
        }
    }

    public enum Sub<Cloning: CloneWitness, Gathering: FromIteratorWitness>: SubWitness
    where Cloning.Value == T, Gathering.Value == HashSet<T, S>, Gathering.A == T {
        public typealias Value = HashSet<T, S>
        public typealias Rhs = HashSet<T, S>
        public typealias Output = HashSet<T, S>

        public static func sub(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            try gatheredSet(value.difference(rhs), Cloning.self, Gathering.self)
        }
    }
}

extension BTreeSet {
    public enum BitAnd<Cloning: CloneWitness, Gathering: FromIteratorWitness>: BitAndWitness
    where Cloning.Value == T, Gathering.Value == BTreeSet<T>, Gathering.A == T {
        public typealias Value = BTreeSet<T>
        public typealias Rhs = BTreeSet<T>
        public typealias Output = BTreeSet<T>

        public static func bitand(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
            try gatheredSet(try value.intersection(rhs), Cloning.self, Gathering.self)
        }
    }

    public enum BitOr<Cloning: CloneWitness, Gathering: FromIteratorWitness>: BitOrWitness
    where Cloning.Value == T, Gathering.Value == BTreeSet<T>, Gathering.A == T {
        public typealias Value = BTreeSet<T>
        public typealias Rhs = BTreeSet<T>
        public typealias Output = BTreeSet<T>

        public static func bitor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
            try gatheredSet(value.union(rhs), Cloning.self, Gathering.self)
        }
    }

    public enum BitXor<Cloning: CloneWitness, Gathering: FromIteratorWitness>: BitXorWitness
    where Cloning.Value == T, Gathering.Value == BTreeSet<T>, Gathering.A == T {
        public typealias Value = BTreeSet<T>
        public typealias Rhs = BTreeSet<T>
        public typealias Output = BTreeSet<T>

        public static func bitxor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
            try gatheredSet(value.symmetricDifference(rhs), Cloning.self, Gathering.self)
        }
    }

    public enum Sub<Cloning: CloneWitness, Gathering: FromIteratorWitness>: SubWitness
    where Cloning.Value == T, Gathering.Value == BTreeSet<T>, Gathering.A == T {
        public typealias Value = BTreeSet<T>
        public typealias Rhs = BTreeSet<T>
        public typealias Output = BTreeSet<T>

        public static func sub(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            try gatheredSet(try value.difference(rhs), Cloning.self, Gathering.self)
        }
    }
}
