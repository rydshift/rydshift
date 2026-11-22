// The impls of the operator traits for an object of one, `DynAuto`, which generic code is handed
// and Rust never calls: an operator takes its operand by value, and an unsized object is none.

extension DynAuto {
    static func unmoved() -> Never {
        fatalError("rydshift: an operator applied to a trait object, which Rust cannot move")
    }

    public enum Add<Rhs, Output>: AddWitness {
        public typealias Value = DynAuto

        public static func add(_ value: DynAuto, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Sub<Rhs, Output>: SubWitness {
        public typealias Value = DynAuto

        public static func sub(_ value: DynAuto, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Mul<Rhs, Output>: MulWitness {
        public typealias Value = DynAuto

        public static func mul(_ value: DynAuto, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Div<Rhs, Output>: DivWitness {
        public typealias Value = DynAuto

        public static func div(_ value: DynAuto, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Rem<Rhs, Output>: RemWitness {
        public typealias Value = DynAuto

        public static func rem(_ value: DynAuto, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum BitAnd<Rhs, Output>: BitAndWitness {
        public typealias Value = DynAuto

        public static func bitand(_ value: DynAuto, _ rhs: Rhs) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum BitOr<Rhs, Output>: BitOrWitness {
        public typealias Value = DynAuto

        public static func bitor(_ value: DynAuto, _ rhs: Rhs) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum BitXor<Rhs, Output>: BitXorWitness {
        public typealias Value = DynAuto

        public static func bitxor(_ value: DynAuto, _ rhs: Rhs) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Shl<Rhs, Output>: ShlWitness {
        public typealias Value = DynAuto

        public static func shl(_ value: DynAuto, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Shr<Rhs, Output>: ShrWitness {
        public typealias Value = DynAuto

        public static func shr(_ value: DynAuto, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Neg<Output>: NegWitness {
        public typealias Value = DynAuto

        public static func neg(_ value: DynAuto, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Not<Output>: NotWitness {
        public typealias Value = DynAuto

        public static func not(_ value: DynAuto) throws(Panic) -> Output {
            unmoved()
        }
    }
}
