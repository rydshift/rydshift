// The operator traits as witnesses: an impl of `Add<Rhs>` for `Value` is a type whose `add` is
// the impl's, and what it gives is its `Output`.

/// `Add<Rhs>` of `Value`.
public protocol AddWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func add(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
}

/// `Sub<Rhs>` of `Value`.
public protocol SubWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func sub(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
}

/// `Mul<Rhs>` of `Value`.
public protocol MulWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func mul(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
}

/// `Div<Rhs>` of `Value`.
public protocol DivWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func div(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
}

/// `Rem<Rhs>` of `Value`.
public protocol RemWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func rem(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
}

/// `BitAnd<Rhs>` of `Value`.
public protocol BitAndWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func bitand(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
}

/// `BitOr<Rhs>` of `Value`.
public protocol BitOrWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func bitor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
}

/// `BitXor<Rhs>` of `Value`.
public protocol BitXorWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func bitxor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
}

/// `Shl<Rhs>` of `Value`.
public protocol ShlWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func shl(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
}

/// `Shr<Rhs>` of `Value`.
public protocol ShrWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func shr(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
}

/// `Neg` of `Value`.
public protocol NegWitness {
    associatedtype Value
    associatedtype Output
    static func neg(_ value: Value) throws(Panic) -> Output
}

/// `Not` of `Value`.
public protocol NotWitness {
    associatedtype Value
    associatedtype Output
    static func not(_ value: Value) throws(Panic) -> Output
}
