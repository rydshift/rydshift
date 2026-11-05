/// `num::Wrapping` of the integer `T`, which a program holds as the integer itself: it writes,
/// compares and hashes as the integer, and these are its operators, each as its impl computes
/// it. `/` and `%` by zero panic inside the impl, wherever they are called.
public enum Wrapping<T: FixedWidthInteger> {
    public enum Add: AddWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func add(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T { value &+ rhs }
    }

    public enum Sub: SubWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func sub(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T { value &- rhs }
    }

    public enum Mul: MulWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        @inlinable
        public static func mul(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T { value &* rhs }
    }

    public enum Div: DivWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        public static func div(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            try Integer<T>.wrappingDiv(value, rhs, at: StdLocations.current.library.wrappingDiv)
        }
    }

    public enum Rem: RemWitness {
        public typealias Value = T
        public typealias Rhs = T
        public typealias Output = T

        public static func rem(_ value: T, _ rhs: T, at location: Location) throws(Panic) -> T {
            try Integer<T>.wrappingRem(value, rhs, at: StdLocations.current.library.wrappingRem)
        }
    }

    public typealias BitAnd = Integer<T>.BitAnd
    public typealias BitOr = Integer<T>.BitOr
    public typealias BitXor = Integer<T>.BitXor
    public typealias Not = Integer<T>.Not

    /// `Shl<usize>`: the shift taken as a `u32`, then modulo the width.
    public enum Shl: ShlWitness {
        public typealias Value = T
        public typealias Rhs = Swift.UInt
        public typealias Output = T

        @inlinable
        public static func shl(_ value: T, _ rhs: Swift.UInt, at location: Location) throws(Panic) -> T {
            Integer<T>.wrappingShl(value, UInt32(truncatingIfNeeded: rhs))
        }
    }

    public enum Shr: ShrWitness {
        public typealias Value = T
        public typealias Rhs = Swift.UInt
        public typealias Output = T

        @inlinable
        public static func shr(_ value: T, _ rhs: Swift.UInt, at location: Location) throws(Panic) -> T {
            Integer<T>.wrappingShr(value, UInt32(truncatingIfNeeded: rhs))
        }
    }

    /// `Wrapping(0) - self`, of every integer.
    public enum Neg: NegWitness {
        public typealias Value = T
        public typealias Output = T

        @inlinable
        public static func neg(_ value: T, at location: Location) throws(Panic) -> T { 0 &- value }
    }

    /// Each compound assignment, whose right side is a `Wrapping` or the integer, both the integer.
    public typealias AddAssign = AddAssigning<Add>
    public typealias SubAssign = SubAssigning<Sub>
    public typealias MulAssign = MulAssigning<Mul>
    public typealias DivAssign = DivAssigning<Div>
    public typealias RemAssign = RemAssigning<Rem>
    public typealias BitAndAssign = BitAndAssigning<BitAnd>
    public typealias BitOrAssign = BitOrAssigning<BitOr>
    public typealias BitXorAssign = BitXorAssigning<BitXor>
    public typealias ShlAssign = ShlAssigning<Shl>
    public typealias ShrAssign = ShrAssigning<Shr>
}
