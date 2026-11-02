// The compound assignment traits as witnesses, each given the place it changes. The standard
// library's impls of numbers and of time write what their operator gives of the value the place
// holds, `*self = *self + rhs`, which `AddAssigning` and its kin are of that operator's witness.

/// `AddAssign<Rhs>` of `Value`.
public protocol AddAssignWitness {
    associatedtype Value
    associatedtype Rhs
    static func addAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic)
}

/// `SubAssign<Rhs>` of `Value`.
public protocol SubAssignWitness {
    associatedtype Value
    associatedtype Rhs
    static func subAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic)
}

/// `MulAssign<Rhs>` of `Value`.
public protocol MulAssignWitness {
    associatedtype Value
    associatedtype Rhs
    static func mulAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic)
}

/// `DivAssign<Rhs>` of `Value`.
public protocol DivAssignWitness {
    associatedtype Value
    associatedtype Rhs
    static func divAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic)
}

/// `RemAssign<Rhs>` of `Value`.
public protocol RemAssignWitness {
    associatedtype Value
    associatedtype Rhs
    static func remAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic)
}

/// `BitAndAssign<Rhs>` of `Value`.
public protocol BitAndAssignWitness {
    associatedtype Value
    associatedtype Rhs
    static func bitandAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic)
}

/// `BitOrAssign<Rhs>` of `Value`.
public protocol BitOrAssignWitness {
    associatedtype Value
    associatedtype Rhs
    static func bitorAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic)
}

/// `BitXorAssign<Rhs>` of `Value`.
public protocol BitXorAssignWitness {
    associatedtype Value
    associatedtype Rhs
    static func bitxorAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic)
}

/// `ShlAssign<Rhs>` of `Value`.
public protocol ShlAssignWitness {
    associatedtype Value
    associatedtype Rhs
    static func shlAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic)
}

/// `ShrAssign<Rhs>` of `Value`.
public protocol ShrAssignWitness {
    associatedtype Value
    associatedtype Rhs
    static func shrAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic)
}

public enum AddAssigning<Operator: AddWitness>: AddAssignWitness
where Operator.Output == Operator.Value {
    public typealias Value = Operator.Value
    public typealias Rhs = Operator.Rhs

    @inlinable
    public static func addAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        target.value = try Operator.add(target.value, rhs, at: location)
    }
}

public enum SubAssigning<Operator: SubWitness>: SubAssignWitness
where Operator.Output == Operator.Value {
    public typealias Value = Operator.Value
    public typealias Rhs = Operator.Rhs

    @inlinable
    public static func subAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        target.value = try Operator.sub(target.value, rhs, at: location)
    }
}

public enum MulAssigning<Operator: MulWitness>: MulAssignWitness
where Operator.Output == Operator.Value {
    public typealias Value = Operator.Value
    public typealias Rhs = Operator.Rhs

    @inlinable
    public static func mulAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        target.value = try Operator.mul(target.value, rhs, at: location)
    }
}

public enum DivAssigning<Operator: DivWitness>: DivAssignWitness
where Operator.Output == Operator.Value {
    public typealias Value = Operator.Value
    public typealias Rhs = Operator.Rhs

    @inlinable
    public static func divAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        target.value = try Operator.div(target.value, rhs, at: location)
    }
}

public enum RemAssigning<Operator: RemWitness>: RemAssignWitness
where Operator.Output == Operator.Value {
    public typealias Value = Operator.Value
    public typealias Rhs = Operator.Rhs

    @inlinable
    public static func remAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        target.value = try Operator.rem(target.value, rhs, at: location)
    }
}

public enum BitAndAssigning<Operator: BitAndWitness>: BitAndAssignWitness
where Operator.Output == Operator.Value {
    public typealias Value = Operator.Value
    public typealias Rhs = Operator.Rhs

    @inlinable
    public static func bitandAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic) {
        target.value = try Operator.bitand(target.value, rhs)
    }
}

public enum BitOrAssigning<Operator: BitOrWitness>: BitOrAssignWitness
where Operator.Output == Operator.Value {
    public typealias Value = Operator.Value
    public typealias Rhs = Operator.Rhs

    @inlinable
    public static func bitorAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic) {
        target.value = try Operator.bitor(target.value, rhs)
    }
}

public enum BitXorAssigning<Operator: BitXorWitness>: BitXorAssignWitness
where Operator.Output == Operator.Value {
    public typealias Value = Operator.Value
    public typealias Rhs = Operator.Rhs

    @inlinable
    public static func bitxorAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic) {
        target.value = try Operator.bitxor(target.value, rhs)
    }
}

public enum ShlAssigning<Operator: ShlWitness>: ShlAssignWitness
where Operator.Output == Operator.Value {
    public typealias Value = Operator.Value
    public typealias Rhs = Operator.Rhs

    @inlinable
    public static func shlAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        target.value = try Operator.shl(target.value, rhs, at: location)
    }
}

public enum ShrAssigning<Operator: ShrWitness>: ShrAssignWitness
where Operator.Output == Operator.Value {
    public typealias Value = Operator.Value
    public typealias Rhs = Operator.Rhs

    @inlinable
    public static func shrAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        target.value = try Operator.shr(target.value, rhs, at: location)
    }
}
