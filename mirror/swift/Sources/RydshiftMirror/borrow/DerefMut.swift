/// `DerefMut` of `Value`, whose `Lent` is a `&mut` of the `Target` of `Bound0`, its impl of
/// `Deref`.
public protocol DerefMutWitness {
    associatedtype Value
    associatedtype Lent
    associatedtype Bound0: DerefWitness where Bound0.Value == Value
    static func derefMut(_ value: MutRef<Value>) throws(Panic) -> Lent
}

extension Vec.AsMutSlice: DerefMutWitness {
    /// `DerefMut` of a vector: a window of all its elements.
    public static func derefMut(_ value: MutRef<Vec<T>>) throws(Panic) -> MutSlice<T> {
        MutSlice(vector: value.value)
    }
}

extension RustString.AsMutStr: DerefMutWitness {
    /// `DerefMut` of `String`: its text, which what is written through the borrow replaces.
    public static func derefMut(_ value: MutRef<RustString>) throws(Panic) -> MutRef<Str> {
        value.value.lentStr()
    }
}
