/// `num::Saturating` of the integer `T`, which a program holds as the integer itself: it writes,
/// compares and hashes as the integer, and these are its operators, each as its impl computes
/// it. `/` by zero panics inside the impl, and so does `%`, the integer's own, by zero and where
/// it overflows.
public enum Saturating<Number: FixedWidthInteger> {
    public enum Add: AddWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func add(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            Integer<Number>.saturatingAdd(value, rhs)
        }
    }

    public enum Sub: SubWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func sub(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            Integer<Number>.saturatingSub(value, rhs)
        }
    }

    public enum Mul: MulWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func mul(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            Integer<Number>.saturatingMul(value, rhs)
        }
    }

    public enum Div: DivWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        public static func div(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.saturatingDiv(value, rhs, at: StdLocations.current.library.saturatingDiv)
        }
    }

    public enum Rem: RemWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        public static func rem(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            try Integer<Number>.rem(value, rhs, at: StdLocations.current.library.saturatingRem)
        }
    }

    public typealias BitAnd = Integer<Number>.BitAnd
    public typealias BitOr = Integer<Number>.BitOr
    public typealias BitXor = Integer<Number>.BitXor
    public typealias Not = Integer<Number>.Not

    /// Each compound assignment, whose right side is a `Saturating` or the integer, both the
    /// integer.
    public typealias AddAssign = AddAssigning<Add>
    public typealias SubAssign = SubAssigning<Sub>
    public typealias MulAssign = MulAssigning<Mul>
    public typealias DivAssign = DivAssigning<Div>
    public typealias RemAssign = RemAssigning<Rem>
    public typealias BitAndAssign = BitAndAssigning<BitAnd>
    public typealias BitOrAssign = BitOrAssigning<BitOr>
    public typealias BitXorAssign = BitXorAssigning<BitXor>
}

extension Saturating where Number: SignedInteger, Number.Magnitude: FixedWidthInteger & UnsignedInteger {
    /// `Neg` of a signed integer: the least value's negation is the greatest.
    public enum Neg: NegWitness {
        public typealias Value = Number
        public typealias Output = Number

        @inlinable
        public static func neg(_ value: Number, at location: Location) throws(Panic) -> Number {
            Integer<Number>.saturatingNeg(value)
        }
    }
}
