/// `num::Saturating` of the integer `T`, which a program holds as the integer itself: it writes,
/// compares and hashes as the integer, and these are its operators, each as its impl computes
/// it. `/` by zero panics inside the impl, and so does `%`, the integer's own, by zero and where
/// it overflows.
public enum Saturating<T: FixedWidthInteger> {
    public enum Add: AddWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func add(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            Integer<T>.saturatingAdd(value, rhs)
        }
    }

    public enum Sub: SubWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func sub(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            Integer<T>.saturatingSub(value, rhs)
        }
    }

    public enum Mul: MulWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func mul(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            Integer<T>.saturatingMul(value, rhs)
        }
    }

    public enum Div: DivWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        public static func div(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            try Integer<T>.saturatingDiv(value, rhs, at: StdLocations.current.library.saturatingDiv)
        }
    }

    public enum Rem: RemWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        public static func rem(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            try Integer<T>.rem(value, rhs, at: StdLocations.current.library.saturatingRem)
        }
    }

    public typealias BitAnd = Integer<T>.BitAnd
    public typealias BitOr = Integer<T>.BitOr
    public typealias BitXor = Integer<T>.BitXor
    public typealias Not = Integer<T>.Not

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

extension Saturating where T: SignedInteger, T.Magnitude: FixedWidthInteger & UnsignedInteger {
    /// `Neg` of a signed integer: the least value's negation is the greatest.
    public enum Neg: NegWitness {
        public typealias Value = T
        public typealias Output = T

        @inlinable
        public static func neg(_ value: T, at location: Location) throws(Panic) -> T {
            Integer<T>.saturatingNeg(value)
        }
    }
}
