/// `dyn AddAssign<Rhs>` and the other compound assignments' objects: the place each was made
/// from, or what its box holds, changed through the concrete type's witness, and the glue that
/// drops what it owns. One runtime type holds each, made by the constructor of its operator.

public struct DynAssign<Right>: PlacedObject {
    public var placeAddress: PlaceAddress?
    let assign: (Right, Location) throws(Panic) -> Void
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    init(_ assign: @escaping (Right, Location) throws(Panic) -> Void, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.assign = assign
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) {
        try glue()
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

extension DynAssign {
    public static func addAssign<Changing: AddAssignWitness>(
        _ place: MutRef<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        DynAssign({ (rhs: Right, location: Location) throws(Panic) in try Changing.addAssign(place, rhs, at: location) }, glue, layout)
    }

    public static func addAssignShared<Changing: AddAssignWitness>(
        _ value: Changing.Value, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        addAssign(ObjectPlace.shared(value), changing, glue, layout)
    }

    public static func addAssignBoxed<Changing: AddAssignWitness>(
        _ value: Box<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        addAssign(ObjectPlace.boxed(value), changing, glue, layout)
    }

    /// The object's own `AddAssign`.
    public enum AddAssign: AddAssignWitness {
        public typealias Value = DynAssign<Right>
        public typealias Rhs = Right

        public static func addAssign(_ target: MutRef<DynAssign<Right>>, _ rhs: Right, at location: Location) throws(Panic) {
            try target.value.assign(rhs, location)
        }
    }
}

extension DynAssign {
    public static func subAssign<Changing: SubAssignWitness>(
        _ place: MutRef<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        DynAssign({ (rhs: Right, location: Location) throws(Panic) in try Changing.subAssign(place, rhs, at: location) }, glue, layout)
    }

    public static func subAssignShared<Changing: SubAssignWitness>(
        _ value: Changing.Value, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        subAssign(ObjectPlace.shared(value), changing, glue, layout)
    }

    public static func subAssignBoxed<Changing: SubAssignWitness>(
        _ value: Box<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        subAssign(ObjectPlace.boxed(value), changing, glue, layout)
    }

    /// The object's own `SubAssign`.
    public enum SubAssign: SubAssignWitness {
        public typealias Value = DynAssign<Right>
        public typealias Rhs = Right

        public static func subAssign(_ target: MutRef<DynAssign<Right>>, _ rhs: Right, at location: Location) throws(Panic) {
            try target.value.assign(rhs, location)
        }
    }
}

extension DynAssign {
    public static func mulAssign<Changing: MulAssignWitness>(
        _ place: MutRef<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        DynAssign({ (rhs: Right, location: Location) throws(Panic) in try Changing.mulAssign(place, rhs, at: location) }, glue, layout)
    }

    public static func mulAssignShared<Changing: MulAssignWitness>(
        _ value: Changing.Value, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        mulAssign(ObjectPlace.shared(value), changing, glue, layout)
    }

    public static func mulAssignBoxed<Changing: MulAssignWitness>(
        _ value: Box<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        mulAssign(ObjectPlace.boxed(value), changing, glue, layout)
    }

    /// The object's own `MulAssign`.
    public enum MulAssign: MulAssignWitness {
        public typealias Value = DynAssign<Right>
        public typealias Rhs = Right

        public static func mulAssign(_ target: MutRef<DynAssign<Right>>, _ rhs: Right, at location: Location) throws(Panic) {
            try target.value.assign(rhs, location)
        }
    }
}

extension DynAssign {
    public static func divAssign<Changing: DivAssignWitness>(
        _ place: MutRef<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        DynAssign({ (rhs: Right, location: Location) throws(Panic) in try Changing.divAssign(place, rhs, at: location) }, glue, layout)
    }

    public static func divAssignShared<Changing: DivAssignWitness>(
        _ value: Changing.Value, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        divAssign(ObjectPlace.shared(value), changing, glue, layout)
    }

    public static func divAssignBoxed<Changing: DivAssignWitness>(
        _ value: Box<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        divAssign(ObjectPlace.boxed(value), changing, glue, layout)
    }

    /// The object's own `DivAssign`.
    public enum DivAssign: DivAssignWitness {
        public typealias Value = DynAssign<Right>
        public typealias Rhs = Right

        public static func divAssign(_ target: MutRef<DynAssign<Right>>, _ rhs: Right, at location: Location) throws(Panic) {
            try target.value.assign(rhs, location)
        }
    }
}

extension DynAssign {
    public static func remAssign<Changing: RemAssignWitness>(
        _ place: MutRef<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        DynAssign({ (rhs: Right, location: Location) throws(Panic) in try Changing.remAssign(place, rhs, at: location) }, glue, layout)
    }

    public static func remAssignShared<Changing: RemAssignWitness>(
        _ value: Changing.Value, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        remAssign(ObjectPlace.shared(value), changing, glue, layout)
    }

    public static func remAssignBoxed<Changing: RemAssignWitness>(
        _ value: Box<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        remAssign(ObjectPlace.boxed(value), changing, glue, layout)
    }

    /// The object's own `RemAssign`.
    public enum RemAssign: RemAssignWitness {
        public typealias Value = DynAssign<Right>
        public typealias Rhs = Right

        public static func remAssign(_ target: MutRef<DynAssign<Right>>, _ rhs: Right, at location: Location) throws(Panic) {
            try target.value.assign(rhs, location)
        }
    }
}

extension DynAssign {
    public static func bitandAssign<Changing: BitAndAssignWitness>(
        _ place: MutRef<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        DynAssign({ (rhs: Right, location: Location) throws(Panic) in try Changing.bitandAssign(place, rhs) }, glue, layout)
    }

    public static func bitandAssignShared<Changing: BitAndAssignWitness>(
        _ value: Changing.Value, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        bitandAssign(ObjectPlace.shared(value), changing, glue, layout)
    }

    public static func bitandAssignBoxed<Changing: BitAndAssignWitness>(
        _ value: Box<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        bitandAssign(ObjectPlace.boxed(value), changing, glue, layout)
    }

    /// The object's own `BitAndAssign`.
    public enum BitAndAssign: BitAndAssignWitness {
        public typealias Value = DynAssign<Right>
        public typealias Rhs = Right

        public static func bitandAssign(_ target: MutRef<DynAssign<Right>>, _ rhs: Right) throws(Panic) {
            try target.value.assign(rhs, Location.libraryCall)
        }
    }
}

extension DynAssign {
    public static func bitorAssign<Changing: BitOrAssignWitness>(
        _ place: MutRef<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        DynAssign({ (rhs: Right, location: Location) throws(Panic) in try Changing.bitorAssign(place, rhs) }, glue, layout)
    }

    public static func bitorAssignShared<Changing: BitOrAssignWitness>(
        _ value: Changing.Value, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        bitorAssign(ObjectPlace.shared(value), changing, glue, layout)
    }

    public static func bitorAssignBoxed<Changing: BitOrAssignWitness>(
        _ value: Box<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        bitorAssign(ObjectPlace.boxed(value), changing, glue, layout)
    }

    /// The object's own `BitOrAssign`.
    public enum BitOrAssign: BitOrAssignWitness {
        public typealias Value = DynAssign<Right>
        public typealias Rhs = Right

        public static func bitorAssign(_ target: MutRef<DynAssign<Right>>, _ rhs: Right) throws(Panic) {
            try target.value.assign(rhs, Location.libraryCall)
        }
    }
}

extension DynAssign {
    public static func bitxorAssign<Changing: BitXorAssignWitness>(
        _ place: MutRef<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        DynAssign({ (rhs: Right, location: Location) throws(Panic) in try Changing.bitxorAssign(place, rhs) }, glue, layout)
    }

    public static func bitxorAssignShared<Changing: BitXorAssignWitness>(
        _ value: Changing.Value, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        bitxorAssign(ObjectPlace.shared(value), changing, glue, layout)
    }

    public static func bitxorAssignBoxed<Changing: BitXorAssignWitness>(
        _ value: Box<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        bitxorAssign(ObjectPlace.boxed(value), changing, glue, layout)
    }

    /// The object's own `BitXorAssign`.
    public enum BitXorAssign: BitXorAssignWitness {
        public typealias Value = DynAssign<Right>
        public typealias Rhs = Right

        public static func bitxorAssign(_ target: MutRef<DynAssign<Right>>, _ rhs: Right) throws(Panic) {
            try target.value.assign(rhs, Location.libraryCall)
        }
    }
}

extension DynAssign {
    public static func shlAssign<Changing: ShlAssignWitness>(
        _ place: MutRef<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        DynAssign({ (rhs: Right, location: Location) throws(Panic) in try Changing.shlAssign(place, rhs, at: location) }, glue, layout)
    }

    public static func shlAssignShared<Changing: ShlAssignWitness>(
        _ value: Changing.Value, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        shlAssign(ObjectPlace.shared(value), changing, glue, layout)
    }

    public static func shlAssignBoxed<Changing: ShlAssignWitness>(
        _ value: Box<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        shlAssign(ObjectPlace.boxed(value), changing, glue, layout)
    }

    /// The object's own `ShlAssign`.
    public enum ShlAssign: ShlAssignWitness {
        public typealias Value = DynAssign<Right>
        public typealias Rhs = Right

        public static func shlAssign(_ target: MutRef<DynAssign<Right>>, _ rhs: Right, at location: Location) throws(Panic) {
            try target.value.assign(rhs, location)
        }
    }
}

extension DynAssign {
    public static func shrAssign<Changing: ShrAssignWitness>(
        _ place: MutRef<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        DynAssign({ (rhs: Right, location: Location) throws(Panic) in try Changing.shrAssign(place, rhs, at: location) }, glue, layout)
    }

    public static func shrAssignShared<Changing: ShrAssignWitness>(
        _ value: Changing.Value, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        shrAssign(ObjectPlace.shared(value), changing, glue, layout)
    }

    public static func shrAssignBoxed<Changing: ShrAssignWitness>(
        _ value: Box<Changing.Value>, _ changing: Changing.Type, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) -> DynAssign<Right> where Changing.Rhs == Right {
        shrAssign(ObjectPlace.boxed(value), changing, glue, layout)
    }

    /// The object's own `ShrAssign`.
    public enum ShrAssign: ShrAssignWitness {
        public typealias Value = DynAssign<Right>
        public typealias Rhs = Right

        public static func shrAssign(_ target: MutRef<DynAssign<Right>>, _ rhs: Right, at location: Location) throws(Panic) {
            try target.value.assign(rhs, location)
        }
    }
}
