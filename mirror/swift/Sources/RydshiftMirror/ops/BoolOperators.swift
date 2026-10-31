// The standard library's impls of the operator traits for `bool`, as witnesses: `&`, `|` and
// `^` read both operands, which a call has already evaluated.

extension Boolean {
    public enum BitAnd: BitAndWitness {
        public typealias Value = Swift.Bool
        public typealias Rhs = Swift.Bool
        public typealias Output = Swift.Bool

        @inlinable
        public static func bitand(_ value: Swift.Bool, _ rhs: Swift.Bool) throws(Panic) -> Swift.Bool {
            value && rhs
        }
    }

    public enum BitOr: BitOrWitness {
        public typealias Value = Swift.Bool
        public typealias Rhs = Swift.Bool
        public typealias Output = Swift.Bool

        @inlinable
        public static func bitor(_ value: Swift.Bool, _ rhs: Swift.Bool) throws(Panic) -> Swift.Bool {
            value || rhs
        }
    }

    public enum BitXor: BitXorWitness {
        public typealias Value = Swift.Bool
        public typealias Rhs = Swift.Bool
        public typealias Output = Swift.Bool

        @inlinable
        public static func bitxor(_ value: Swift.Bool, _ rhs: Swift.Bool) throws(Panic) -> Swift.Bool {
            value != rhs
        }
    }

    public enum Not: NotWitness {
        public typealias Value = Swift.Bool
        public typealias Output = Swift.Bool

        @inlinable
        public static func not(_ value: Swift.Bool) throws(Panic) -> Swift.Bool { !value }
    }

    public typealias BitAndAssign = BitAndAssigning<BitAnd>
    public typealias BitOrAssign = BitOrAssigning<BitOr>
    public typealias BitXorAssign = BitXorAssigning<BitXor>
}
