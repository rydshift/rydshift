// The standard library's impls of `Hash`, each writing what Rust's writes, by the same methods of
// the hasher, so a hasher of the program's that overrides one is asked as Rust's is.

extension Integer {
    /// An integer is written by the method of its width and sign; a slice of them is one write of
    /// all their bytes, as Rust's `hash_slice` of an integer is.
    public enum Hash: HashWitness {
        public typealias Value = Number

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Number, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            if Number.self == Swift.Int.self { return try Hashing.writeIsize(state, Swift.Int(truncatingIfNeeded: value)) }
            if Number.self == Swift.UInt.self { return try Hashing.writeUsize(state, Swift.UInt(truncatingIfNeeded: value)) }
            switch (Number.isSigned, Number.bitWidth) {
            case (false, 8): try Hashing.writeU8(state, UInt8(truncatingIfNeeded: value))
            case (false, 16): try Hashing.writeU16(state, UInt16(truncatingIfNeeded: value))
            case (false, 32): try Hashing.writeU32(state, UInt32(truncatingIfNeeded: value))
            case (false, 64): try Hashing.writeU64(state, UInt64(truncatingIfNeeded: value))
            case (false, 128): try Hashing.writeU128(state, UInt128(truncatingIfNeeded: value))
            case (true, 8): try Hashing.writeI8(state, Int8(truncatingIfNeeded: value))
            case (true, 16): try Hashing.writeI16(state, Int16(truncatingIfNeeded: value))
            case (true, 32): try Hashing.writeI32(state, Int32(truncatingIfNeeded: value))
            case (true, 64): try Hashing.writeI64(state, Int64(truncatingIfNeeded: value))
            default: try Hashing.writeI128(state, Int128(truncatingIfNeeded: value))
            }
        }

        public static func hashSlice<State, Hashing: HasherWitness>(
            _ values: ArraySlice<Number>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.write(state, values.flatMap(littleEndian)[...])
        }
    }
}

extension Boolean {
    public enum Hash: HashWitness {
        public typealias Value = Swift.Bool

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Swift.Bool, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeU8(state, value ? 1 : 0)
        }
    }
}

extension Unit {
    public enum Hash: HashWitness {
        public typealias Value = ()

        public static func hash<State, Hashing: HasherWitness>(
            _ value: (), _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {}
    }
}

extension Char {
    public enum Hash: HashWitness {
        public typealias Value = Unicode.Scalar

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Unicode.Scalar, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeU32(state, value.value)
        }
    }
}

extension Str {
    public enum Hash: HashWitness {
        public typealias Value = Str

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Str, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeStr(state, value)
        }
    }
}

extension RustString {
    public enum Hash: HashWitness {
        public typealias Value = RustString

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustString, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeStr(state, value.str)
        }
    }
}

extension Option {
    /// The discriminant as an `isize`, then the payload, as the derive writes them.
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Subject {
        public typealias Value = Subject?

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Subject?, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeIsize(state, value == nil ? 0 : 1)
            if let payload = value { try Held.hash(payload, state, hashing) }
        }
    }
}

extension Slices {
    /// The length, then the elements by their `hash_slice`.
    public enum Hash<Element: HashWitness>: HashWitness where Element.Value == Held {
        public typealias Value = ArraySlice<Held>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: ArraySlice<Held>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeLengthPrefix(state, Swift.UInt(value.count))
            try Element.hashSlice(value, state, hashing)
        }
    }
}

extension Vec {
    /// A vector is hashed as the slice of its elements.
    public enum Hash<Element: HashWitness>: HashWitness where Element.Value == Held {
        public typealias Value = Vec<Held>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Vec<Held>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Slices<Held>.Hash<Element>.hash(value.elements[...], state, hashing)
        }
    }
}

extension Arrays {
    /// An array is hashed as the slice of its elements.
    public enum Hash<Element: HashWitness>: HashWitness where Element.Value == Held {
        public typealias Value = [Held]

        public static func hash<State, Hashing: HasherWitness>(
            _ value: [Held], _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Slices<Held>.Hash<Element>.hash(value[...], state, hashing)
        }
    }
}

extension Box {
    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Subject {
        public typealias Value = Box<Subject>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Box<Subject>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.value, state, hashing)
        }
    }
}

/// `Hash` of a tuple of two fields or more: each field in its order.
public struct TupleHash<each Field: HashWitness>: HashWitness {
    public typealias Value = (repeat (each Field).Value)

    public static func hash<State, Hashing: HasherWitness>(
        _ value: Value, _ state: MutRef<State>, _ hashing: Hashing.Type
    ) throws(Panic) where Hashing.Value == State {
        for (field, witness) in repeat (each value, (each Field).self) {
            try witness.hash(field, state, hashing)
        }
    }
}

extension RustResult {
    /// The discriminant as an `isize`, then the payload, as the derive writes them.
    public enum Hash<Held: HashWitness, Failure: HashWitness>: HashWitness
    where Held.Value == Element, Failure.Value == FailureType {
        public typealias Value = RustResult<Element, FailureType>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustResult<Element, FailureType>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            switch value {
            case .ok(let held):
                try Hashing.writeIsize(state, 0)
                try Held.hash(held, state, hashing)
            case .err(let failure):
                try Hashing.writeIsize(state, 1)
                try Failure.hash(failure, state, hashing)
            }
        }
    }
}

extension Ordering {
    /// The discriminant, an `i8` as `Ordering`'s `repr` declares it.
    public enum Hash: HashWitness {
        public typealias Value = Ordering

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Ordering, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeI8(state, value.rawValue)
        }
    }
}
