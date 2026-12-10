// The compound assignment traits of a value of an associated type generic over parameters of its
// own, which generic code holds as another type than the impl's (`ErasedAssociated.swift`): each
// forwards to the impl's, handed the place as one of the impl's type.

/// `AddAssign<Rhs>` of such a value.
public protocol ErasedAddAssign: AddAssignWitness {
    static var erased: any AddAssignWitness.Type { get }
}

extension ErasedAddAssign {
    public static func addAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try erasedAddAssign(erased, target, rhs, location)
    }
}

func erasedAddAssign<Witness: AddAssignWitness, Value, Rhs>(
    _ witness: Witness.Type, _ target: MutRef<Value>, _ rhs: Rhs, _ location: Location
) throws(Panic) {
    try Witness.addAssign(target.recast(Witness.Value.self), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location)
}

/// `SubAssign<Rhs>` of such a value.
public protocol ErasedSubAssign: SubAssignWitness {
    static var erased: any SubAssignWitness.Type { get }
}

extension ErasedSubAssign {
    public static func subAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try erasedSubAssign(erased, target, rhs, location)
    }
}

func erasedSubAssign<Witness: SubAssignWitness, Value, Rhs>(
    _ witness: Witness.Type, _ target: MutRef<Value>, _ rhs: Rhs, _ location: Location
) throws(Panic) {
    try Witness.subAssign(target.recast(Witness.Value.self), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location)
}

/// `MulAssign<Rhs>` of such a value.
public protocol ErasedMulAssign: MulAssignWitness {
    static var erased: any MulAssignWitness.Type { get }
}

extension ErasedMulAssign {
    public static func mulAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try erasedMulAssign(erased, target, rhs, location)
    }
}

func erasedMulAssign<Witness: MulAssignWitness, Value, Rhs>(
    _ witness: Witness.Type, _ target: MutRef<Value>, _ rhs: Rhs, _ location: Location
) throws(Panic) {
    try Witness.mulAssign(target.recast(Witness.Value.self), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location)
}

/// `DivAssign<Rhs>` of such a value.
public protocol ErasedDivAssign: DivAssignWitness {
    static var erased: any DivAssignWitness.Type { get }
}

extension ErasedDivAssign {
    public static func divAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try erasedDivAssign(erased, target, rhs, location)
    }
}

func erasedDivAssign<Witness: DivAssignWitness, Value, Rhs>(
    _ witness: Witness.Type, _ target: MutRef<Value>, _ rhs: Rhs, _ location: Location
) throws(Panic) {
    try Witness.divAssign(target.recast(Witness.Value.self), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location)
}

/// `RemAssign<Rhs>` of such a value.
public protocol ErasedRemAssign: RemAssignWitness {
    static var erased: any RemAssignWitness.Type { get }
}

extension ErasedRemAssign {
    public static func remAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try erasedRemAssign(erased, target, rhs, location)
    }
}

func erasedRemAssign<Witness: RemAssignWitness, Value, Rhs>(
    _ witness: Witness.Type, _ target: MutRef<Value>, _ rhs: Rhs, _ location: Location
) throws(Panic) {
    try Witness.remAssign(target.recast(Witness.Value.self), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location)
}

/// `BitAndAssign<Rhs>` of such a value.
public protocol ErasedBitAndAssign: BitAndAssignWitness {
    static var erased: any BitAndAssignWitness.Type { get }
}

extension ErasedBitAndAssign {
    public static func bitandAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic) {
        try erasedBitAndAssign(erased, target, rhs)
    }
}

func erasedBitAndAssign<Witness: BitAndAssignWitness, Value, Rhs>(
    _ witness: Witness.Type, _ target: MutRef<Value>, _ rhs: Rhs
) throws(Panic) {
    try Witness.bitandAssign(target.recast(Witness.Value.self), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"))
}

/// `BitOrAssign<Rhs>` of such a value.
public protocol ErasedBitOrAssign: BitOrAssignWitness {
    static var erased: any BitOrAssignWitness.Type { get }
}

extension ErasedBitOrAssign {
    public static func bitorAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic) {
        try erasedBitOrAssign(erased, target, rhs)
    }
}

func erasedBitOrAssign<Witness: BitOrAssignWitness, Value, Rhs>(
    _ witness: Witness.Type, _ target: MutRef<Value>, _ rhs: Rhs
) throws(Panic) {
    try Witness.bitorAssign(target.recast(Witness.Value.self), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"))
}

/// `BitXorAssign<Rhs>` of such a value.
public protocol ErasedBitXorAssign: BitXorAssignWitness {
    static var erased: any BitXorAssignWitness.Type { get }
}

extension ErasedBitXorAssign {
    public static func bitxorAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic) {
        try erasedBitXorAssign(erased, target, rhs)
    }
}

func erasedBitXorAssign<Witness: BitXorAssignWitness, Value, Rhs>(
    _ witness: Witness.Type, _ target: MutRef<Value>, _ rhs: Rhs
) throws(Panic) {
    try Witness.bitxorAssign(target.recast(Witness.Value.self), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"))
}

/// `ShlAssign<Rhs>` of such a value.
public protocol ErasedShlAssign: ShlAssignWitness {
    static var erased: any ShlAssignWitness.Type { get }
}

extension ErasedShlAssign {
    public static func shlAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try erasedShlAssign(erased, target, rhs, location)
    }
}

func erasedShlAssign<Witness: ShlAssignWitness, Value, Rhs>(
    _ witness: Witness.Type, _ target: MutRef<Value>, _ rhs: Rhs, _ location: Location
) throws(Panic) {
    try Witness.shlAssign(target.recast(Witness.Value.self), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location)
}

/// `ShrAssign<Rhs>` of such a value.
public protocol ErasedShrAssign: ShrAssignWitness {
    static var erased: any ShrAssignWitness.Type { get }
}

extension ErasedShrAssign {
    public static func shrAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try erasedShrAssign(erased, target, rhs, location)
    }
}

func erasedShrAssign<Witness: ShrAssignWitness, Value, Rhs>(
    _ witness: Witness.Type, _ target: MutRef<Value>, _ rhs: Rhs, _ location: Location
) throws(Panic) {
    try Witness.shrAssign(target.recast(Witness.Value.self), castOrAbort(rhs, Witness.Rhs.self, "Witness.Rhs"), at: location)
}
