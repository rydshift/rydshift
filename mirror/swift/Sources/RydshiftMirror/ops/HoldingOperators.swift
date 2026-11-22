// The impls of the operator traits of an object that only holds its value, which generic code is
// handed and Rust never calls: an operator takes its operand by value, and an unsized object is
// none.

extension HoldingObject {
    static func unmoved() -> Never {
        fatalError("rydshift: an operator applied to a trait object, which Rust cannot move")
    }

    public enum Add<Value, Rhs, Output>: AddWitness {
        public static func add(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Sub<Value, Rhs, Output>: SubWitness {
        public static func sub(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Mul<Value, Rhs, Output>: MulWitness {
        public static func mul(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Div<Value, Rhs, Output>: DivWitness {
        public static func div(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Rem<Value, Rhs, Output>: RemWitness {
        public static func rem(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum BitAnd<Value, Rhs, Output>: BitAndWitness {
        public static func bitand(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum BitOr<Value, Rhs, Output>: BitOrWitness {
        public static func bitor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum BitXor<Value, Rhs, Output>: BitXorWitness {
        public static func bitxor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Shl<Value, Rhs, Output>: ShlWitness {
        public static func shl(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Shr<Value, Rhs, Output>: ShrWitness {
        public static func shr(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Neg<Value, Output>: NegWitness {
        public static func neg(_ value: Value, at location: Location) throws(Panic) -> Output {
            unmoved()
        }
    }

    public enum Not<Value, Output>: NotWitness {
        public static func not(_ value: Value) throws(Panic) -> Output {
            unmoved()
        }
    }
}
