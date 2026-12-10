// The standard library's impls of the operator traits for an integer, as witnesses. Each checks
// for overflow as Rust's operator does with overflow checks, and its `Wrapping` kin wraps as one
// does without them; a division and a remainder panic alike either way, so they have one.

extension Integer {
    public enum Add: AddWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func add(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.add(value, rhs, at: location)
        }
    }

    public enum Sub: SubWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func sub(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.sub(value, rhs, at: location)
        }
    }

    public enum Mul: MulWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func mul(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.mul(value, rhs, at: location)
        }
    }

    public enum Div: DivWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func div(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.div(value, rhs, at: location)
        }
    }

    public enum Rem: RemWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func rem(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.rem(value, rhs, at: location)
        }
    }

    public enum BitAnd: BitAndWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func bitand(_ value: Number, _ rhs: Number) throws(Panic) -> Number { value & rhs }
    }

    public enum BitOr: BitOrWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func bitor(_ value: Number, _ rhs: Number) throws(Panic) -> Number { value | rhs }
    }

    public enum BitXor: BitXorWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func bitxor(_ value: Number, _ rhs: Number) throws(Panic) -> Number { value ^ rhs }
    }

    /// `Shl<R>`, by an integer of any width: a shift by the width or more panics.
    public enum Shl<Shift: BinaryInteger>: ShlWitness {
        public typealias Value = Number
        public typealias Rhs = Shift
        public typealias Output = Number

        @inlinable
        public static func shl(_ value: Number, _ rhs: Shift, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.shl(value, rhs, at: location)
        }
    }

    public enum Shr<Shift: BinaryInteger>: ShrWitness {
        public typealias Value = Number
        public typealias Rhs = Shift
        public typealias Output = Number

        @inlinable
        public static func shr(_ value: Number, _ rhs: Shift, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.shr(value, rhs, at: location)
        }
    }

    public enum Neg: NegWitness {
        public typealias Value = Number
        public typealias Output = Number

        @inlinable
        public static func neg(_ value: Number, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.neg(value, at: location)
        }
    }

    public enum Not: NotWitness {
        public typealias Value = Number
        public typealias Output = Number

        @inlinable
        public static func not(_ value: Number) throws(Panic) -> Number { ~value }
    }

    public typealias AddAssign = AddAssigning<Add>
    public typealias SubAssign = SubAssigning<Sub>
    public typealias MulAssign = MulAssigning<Mul>
    public typealias DivAssign = DivAssigning<Div>
    public typealias RemAssign = RemAssigning<Rem>
    public typealias BitAndAssign = BitAndAssigning<BitAnd>
    public typealias BitOrAssign = BitOrAssigning<BitOr>
    public typealias BitXorAssign = BitXorAssigning<BitXor>
    public typealias ShlAssign<Shift: BinaryInteger> = ShlAssigning<Shl<Shift>>
    public typealias ShrAssign<Shift: BinaryInteger> = ShrAssigning<Shr<Shift>>
}

extension Integer {
    public enum WrappingAdd: AddWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func add(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number { value &+ rhs }
    }

    public enum WrappingSub: SubWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func sub(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number { value &- rhs }
    }

    public enum WrappingMul: MulWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func mul(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number { value &* rhs }
    }

    /// `Shl<R>` that takes the shift modulo the width.
    public enum WrappingShl<Shift: BinaryInteger>: ShlWitness {
        public typealias Value = Number
        public typealias Rhs = Shift
        public typealias Output = Number

        @inlinable
        public static func shl(_ value: Number, _ rhs: Shift, at location: Location) throws(Panic) -> Number {
            Integer<Number>.wrappingShl(value, rhs)
        }
    }

    public enum WrappingShr<Shift: BinaryInteger>: ShrWitness {
        public typealias Value = Number
        public typealias Rhs = Shift
        public typealias Output = Number

        @inlinable
        public static func shr(_ value: Number, _ rhs: Shift, at location: Location) throws(Panic) -> Number {
            Integer<Number>.wrappingShr(value, rhs)
        }
    }

    public enum WrappingNeg: NegWitness {
        public typealias Value = Number
        public typealias Output = Number

        @inlinable
        public static func neg(_ value: Number, at location: Location) throws(Panic) -> Number { 0 &- value }
    }

    public typealias WrappingAddAssign = AddAssigning<WrappingAdd>
    public typealias WrappingSubAssign = SubAssigning<WrappingSub>
    public typealias WrappingMulAssign = MulAssigning<WrappingMul>
    public typealias WrappingShlAssign<Shift: BinaryInteger> = ShlAssigning<WrappingShl<Shift>>
    public typealias WrappingShrAssign<Shift: BinaryInteger> = ShrAssigning<WrappingShr<Shift>>
}
