// The standard library's impls of the operator traits for a float, as witnesses: IEEE 754's
// arithmetic, and a remainder of a division truncated toward zero, as Rust's `%` is.

extension Floating {
    public enum Add: AddWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func add(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number { value + rhs }
    }

    public enum Sub: SubWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func sub(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number { value - rhs }
    }

    public enum Mul: MulWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func mul(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number { value * rhs }
    }

    public enum Div: DivWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func div(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number { value / rhs }
    }

    public enum Rem: RemWitness {
        public typealias Value = Number
        public typealias Rhs = Number
        public typealias Output = Number

        @inlinable
        public static func rem(_ value: Number, _ rhs: Number, at location: Location) throws(Panic) -> Number {
            value.truncatingRemainder(dividingBy: rhs)
        }
    }

    public enum Neg: NegWitness {
        public typealias Value = Number
        public typealias Output = Number

        @inlinable
        public static func neg(_ value: Number, at location: Location) throws(Panic) -> Number { -value }
    }

    public typealias AddAssign = AddAssigning<Add>
    public typealias SubAssign = SubAssigning<Sub>
    public typealias MulAssign = MulAssigning<Mul>
    public typealias DivAssign = DivAssigning<Div>
    public typealias RemAssign = RemAssigning<Rem>
}
