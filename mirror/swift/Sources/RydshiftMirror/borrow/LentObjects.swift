/// An object of the runtime's that takes another's contents in place, keeping its identity, and
/// gives back what it held as an object of its own.
public protocol ExchangedInPlace: AnyObject {
    func replace(with other: Self) -> Self
}

extension RustString: ExchangedInPlace {}
extension Vec: ExchangedInPlace {}
extension Waker: ExchangedInPlace {}
extension Context: ExchangedInPlace {}

/// `impl<T> BorrowMut<T> for &mut T`, `AsMut` and `DerefMut` of an object of the runtime's, which
/// Swift holds as the object, lent to generic code that writes through a `MutRef` of the target:
/// what is written into the place is taken by the object in place, as the caller holds it.
public enum LentExchanged<Held: ExchangedInPlace>: AsMutWitness, BorrowMutWitness, DerefMutWitness {
    public typealias Value = Held
    public typealias Lent = MutRef<Held>
    public typealias Bound0 = Itself<Held>

    /// A `MutRef` of the object the place holds, which a write replaces the contents of.
    static func lent(_ value: MutRef<Held>) -> MutRef<Held> {
        let object = value.value
        return MutRef(
            get: { object },
            set: { (written: Held) in
                if written !== object { _ = object.replace(with: written) }
            },
            exchange: { (replacing: Held) in object.replace(with: replacing) })
    }

    public static func asMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { lent(value) }

    public static func borrowMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { lent(value) }

    public static func derefMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { lent(value) }
}
