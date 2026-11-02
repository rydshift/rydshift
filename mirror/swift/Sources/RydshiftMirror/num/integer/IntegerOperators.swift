// The standard library's impls of the operator traits for an integer, as witnesses. Each checks
// for overflow as Rust's operator does with overflow checks, and its `Wrapping` kin wraps as one
// does without them; a division and a remainder panic alike either way, so they have one.

extension Integer {
    public enum Add: AddWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func add(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            try Integer<T>.add(value, rhs, at: location)
        }
    }

    public enum Sub: SubWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func sub(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            try Integer<T>.sub(value, rhs, at: location)
        }
    }

    public enum Mul: MulWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func mul(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            try Integer<T>.mul(value, rhs, at: location)
        }
    }

    public enum Div: DivWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func div(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            try Integer<T>.div(value, rhs, at: location)
        }
    }

    public enum Rem: RemWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func rem(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            try Integer<T>.rem(value, rhs, at: location)
        }
    }

    public enum BitAnd: BitAndWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func bitand(_ value: T, _ rhs: T) throws(Panic) -> T { value & rhs }
    }

    public enum BitOr: BitOrWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func bitor(_ value: T, _ rhs: T) throws(Panic) -> T { value | rhs }
    }

    public enum BitXor: BitXorWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func bitxor(_ value: T, _ rhs: T) throws(Panic) -> T { value ^ rhs }
    }

    /// `Shl<R>`, by an integer of any width: a shift by the width or more panics.
    public enum Shl<R: BinaryInteger>: ShlWitness {
        public typealias Value = T
        public typealias Rhs = R
        public typealias Output = T

        @inlinable
        public static func shl(_ value: T, _ rhs: R, at location: Location) throws(Panic) -> T {
            try Integer<T>.shl(value, rhs, at: location)
        }
    }

    public enum Shr<R: BinaryInteger>: ShrWitness {
        public typealias Value = T
        public typealias Rhs = R
        public typealias Output = T

        @inlinable
        public static func shr(_ value: T, _ rhs: R, at location: Location) throws(Panic) -> T {
            try Integer<T>.shr(value, rhs, at: location)
        }
    }

    public enum Neg: NegWitness {
        public typealias Value = T
        public typealias Output = T

        @inlinable
        public static func neg(_ value: T, at location: Location) throws(Panic) -> T {
            try Integer<T>.neg(value, at: location)
        }
    }

    public enum Not: NotWitness {
        public typealias Value = T
        public typealias Output = T

        @inlinable
        public static func not(_ value: T) throws(Panic) -> T { ~value }
    }

    public typealias AddAssign = AddAssigning<Add>
    public typealias SubAssign = SubAssigning<Sub>
    public typealias MulAssign = MulAssigning<Mul>
    public typealias DivAssign = DivAssigning<Div>
    public typealias RemAssign = RemAssigning<Rem>
    public typealias BitAndAssign = BitAndAssigning<BitAnd>
    public typealias BitOrAssign = BitOrAssigning<BitOr>
    public typealias BitXorAssign = BitXorAssigning<BitXor>
    public typealias ShlAssign<R: BinaryInteger> = ShlAssigning<Shl<R>>
    public typealias ShrAssign<R: BinaryInteger> = ShrAssigning<Shr<R>>
}

extension Integer {
    public enum WrappingAdd: AddWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func add(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T { value &+ rhs }
    }

    public enum WrappingSub: SubWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func sub(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T { value &- rhs }
    }

    public enum WrappingMul: MulWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func mul(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T { value &* rhs }
    }

    /// `Shl<R>` that takes the shift modulo the width.
    public enum WrappingShl<R: BinaryInteger>: ShlWitness {
        public typealias Value = T
        public typealias Rhs = R
        public typealias Output = T

        @inlinable
        public static func shl(_ value: T, _ rhs: R, at location: Location) throws(Panic) -> T {
            Integer<T>.wrappingShl(value, rhs)
        }
    }

    public enum WrappingShr<R: BinaryInteger>: ShrWitness {
        public typealias Value = T
        public typealias Rhs = R
        public typealias Output = T

        @inlinable
        public static func shr(_ value: T, _ rhs: R, at location: Location) throws(Panic) -> T {
            Integer<T>.wrappingShr(value, rhs)
        }
    }

    public enum WrappingNeg: NegWitness {
        public typealias Value = T
        public typealias Output = T

        @inlinable
        public static func neg(_ value: T, at location: Location) throws(Panic) -> T { 0 &- value }
    }

    public typealias WrappingAddAssign = AddAssigning<WrappingAdd>
    public typealias WrappingSubAssign = SubAssigning<WrappingSub>
    public typealias WrappingMulAssign = MulAssigning<WrappingMul>
    public typealias WrappingShlAssign<R: BinaryInteger> = ShlAssigning<WrappingShl<R>>
    public typealias WrappingShrAssign<R: BinaryInteger> = ShrAssigning<WrappingShr<R>>
}
