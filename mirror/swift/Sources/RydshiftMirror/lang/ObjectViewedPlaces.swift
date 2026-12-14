// What a trait object of the program's is to a bound by its supertraits that index it, change it
// by an operator or poll it, through the runtime's object of each (`lang/ObjectViews.swift`).

public enum ViewedIndex<View: ObjectView, Inner: IndexWitness>: IndexWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Idx = Inner.Idx
    public typealias Output = Inner.Output

    public static func index(_ value: Value, _ index: Idx, at location: Location) throws(Panic) -> Output {
        try Inner.index(View.view(value), index, at: location)
    }
}

public enum ViewedIndexMut<View: ObjectView, Inner: IndexMutWitness>: IndexMutWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Idx = Inner.Idx
    public typealias Lent = Inner.Lent
    public typealias Bound0 = ViewedIndex<View, Inner.Bound0>

    public static func indexMut(_ value: MutRef<Value>, _ index: Idx, at location: Location) throws(Panic) -> Lent {
        try Inner.indexMut(View.lent(value), index, at: location)
    }
}

public enum ViewedFuture<View: ObjectView, Inner: FutureWitness>: FutureWitness where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Output = Inner.Output

    public static func poll(_ future: MutRef<Value>, _ context: Context) throws(Panic) -> Poll<Output> {
        try Inner.poll(View.lent(future), context)
    }

    public static func poll(_ future: MutRef<Value>, _ context: Context, at location: Location) throws(Panic)
        -> Poll<Output>
    {
        try Inner.poll(View.lent(future), context, at: location)
    }
}

extension Future {
    /// A trait object's view of its value as the future it is: each poll polls the value where it
    /// is, whatever an earlier one gave, and the view drops it as the object does.
    public static func viewing<Witness: FutureWitness>(
        _ place: MutRef<Witness.Value>, _ witness: Witness.Type, _ glue: @escaping () throws(Panic) -> Void,
        _ layout: RustLayout
    ) -> Future<Output> where Witness.Output == Output {
        placing(witness, place, dropping: { (_: Witness.Value) throws(Panic) in try glue() })
    }

    /// The same of a value the object was lent shared, which nothing polls.
    public static func viewingShared<Witness: FutureWitness>(
        _ value: Witness.Value, _ witness: Witness.Type, _ glue: @escaping () throws(Panic) -> Void,
        _ layout: RustLayout
    ) -> Future<Output> where Witness.Output == Output {
        viewing(ObjectPlace.shared(value), witness, glue, layout)
    }
}

public enum ViewedAddAssign<View: ObjectView, Inner: AddAssignWitness>: AddAssignWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Rhs = Inner.Rhs

    public static func addAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Inner.addAssign(View.lent(target), rhs, at: location)
    }
}

public enum ViewedSubAssign<View: ObjectView, Inner: SubAssignWitness>: SubAssignWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Rhs = Inner.Rhs

    public static func subAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Inner.subAssign(View.lent(target), rhs, at: location)
    }
}

public enum ViewedMulAssign<View: ObjectView, Inner: MulAssignWitness>: MulAssignWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Rhs = Inner.Rhs

    public static func mulAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Inner.mulAssign(View.lent(target), rhs, at: location)
    }
}

public enum ViewedDivAssign<View: ObjectView, Inner: DivAssignWitness>: DivAssignWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Rhs = Inner.Rhs

    public static func divAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Inner.divAssign(View.lent(target), rhs, at: location)
    }
}

public enum ViewedRemAssign<View: ObjectView, Inner: RemAssignWitness>: RemAssignWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Rhs = Inner.Rhs

    public static func remAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Inner.remAssign(View.lent(target), rhs, at: location)
    }
}

public enum ViewedBitAndAssign<View: ObjectView, Inner: BitAndAssignWitness>: BitAndAssignWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Rhs = Inner.Rhs

    public static func bitandAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic) {
        try Inner.bitandAssign(View.lent(target), rhs)
    }
}

public enum ViewedBitOrAssign<View: ObjectView, Inner: BitOrAssignWitness>: BitOrAssignWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Rhs = Inner.Rhs

    public static func bitorAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic) {
        try Inner.bitorAssign(View.lent(target), rhs)
    }
}

public enum ViewedBitXorAssign<View: ObjectView, Inner: BitXorAssignWitness>: BitXorAssignWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Rhs = Inner.Rhs

    public static func bitxorAssign(_ target: MutRef<Value>, _ rhs: Rhs) throws(Panic) {
        try Inner.bitxorAssign(View.lent(target), rhs)
    }
}

public enum ViewedShlAssign<View: ObjectView, Inner: ShlAssignWitness>: ShlAssignWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Rhs = Inner.Rhs

    public static func shlAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Inner.shlAssign(View.lent(target), rhs, at: location)
    }
}

public enum ViewedShrAssign<View: ObjectView, Inner: ShrAssignWitness>: ShrAssignWitness
where Inner.Value == View.ViewedObject {
    public typealias Value = View.Value
    public typealias Rhs = Inner.Rhs

    public static func shrAssign(_ target: MutRef<Value>, _ rhs: Rhs, at location: Location) throws(Panic) {
        try Inner.shrAssign(View.lent(target), rhs, at: location)
    }
}
