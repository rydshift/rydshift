// The operator traits as witnesses: an impl of `Add<Rhs>` for `Value` is a type whose `add` is
// the impl's, and what it gives is its `Output`, which its `_dropOutput` drops. Each impl of the
// program's writes its own; the runtime's give values that run no glue, which the defaults drop.

/// `Add<Rhs>` of `Value`.
public protocol AddWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func add(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `Sub<Rhs>` of `Value`.
public protocol SubWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func sub(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `Mul<Rhs>` of `Value`.
public protocol MulWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func mul(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `Div<Rhs>` of `Value`.
public protocol DivWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func div(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `Rem<Rhs>` of `Value`.
public protocol RemWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func rem(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `BitAnd<Rhs>` of `Value`.
public protocol BitAndWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func bitand(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `BitOr<Rhs>` of `Value`.
public protocol BitOrWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func bitor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `BitXor<Rhs>` of `Value`.
public protocol BitXorWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func bitxor(_ value: Value, _ rhs: Rhs) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `Shl<Rhs>` of `Value`.
public protocol ShlWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func shl(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `Shr<Rhs>` of `Value`.
public protocol ShrWitness {
    associatedtype Value
    associatedtype Rhs
    associatedtype Output
    static func shr(_ value: Value, _ rhs: Rhs, at location: Location) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `Neg` of `Value`.
public protocol NegWitness {
    associatedtype Value
    associatedtype Output
    static func neg(_ value: Value, at location: Location) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

/// `Not` of `Value`.
public protocol NotWitness {
    associatedtype Value
    associatedtype Output
    static func not(_ value: Value) throws(Panic) -> Output
    static func _dropOutput(_ output: Output) throws(Panic)
}

extension AddWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension SubWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension MulWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension DivWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension RemWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension BitAndWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension BitOrWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension BitXorWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension ShlWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension ShrWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension NegWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}

extension NotWitness {
    public static func _dropOutput(_ output: Output) throws(Panic) {}
}
