/// An object of the runtime's that takes another's contents in place, keeping its identity, and
/// gives back what it held as an object of its own, of the class it names.
public protocol ExchangedInPlace: AnyObject {
    associatedtype Exchanged
    func replace(with other: Exchanged) -> Exchanged
}

extension RustString: ExchangedInPlace {}
extension Vec: ExchangedInPlace {}
extension VecDeque: ExchangedInPlace {}
extension LinkedList: ExchangedInPlace {}
extension BinaryHeap: ExchangedInPlace {}
extension PeekMut: ExchangedInPlace {}
extension HashMap: ExchangedInPlace {}
extension HashSet: ExchangedInPlace {}
extension BTreeMap: ExchangedInPlace {}
extension BTreeSet: ExchangedInPlace {}
extension Box: ExchangedInPlace {}
extension Rc: ExchangedInPlace {}
extension Cell: ExchangedInPlace {}
extension RefCell: ExchangedInPlace {}
extension OnceCell: ExchangedInPlace {}
extension LazyCell: ExchangedInPlace {}
extension Mutex: ExchangedInPlace {}
extension RwLock: ExchangedInPlace {}
extension RustAtomic: ExchangedInPlace {}
extension Cursor: ExchangedInPlace {}
extension IoTake: ExchangedInPlace {}
extension IoChain: ExchangedInPlace {}
extension BufReader: ExchangedInPlace {}
extension BufWriter: ExchangedInPlace {}
extension LineWriter: ExchangedInPlace {}
extension Formatter: ExchangedInPlace {}
extension DebugStruct: ExchangedInPlace {}
extension DebugTuple: ExchangedInPlace {}
extension DebugList: ExchangedInPlace {}
extension DebugMap: ExchangedInPlace {}
extension Future: ExchangedInPlace {}
extension Waker: ExchangedInPlace {}
extension Context: ExchangedInPlace {}

/// A `MutRef` of `object`, which takes in place what is written into it, by `exchange`.
func lentObject<Held: AnyObject>(_ object: Held, _ exchange: @escaping (Held) -> Held) -> MutRef<Held> {
    MutRef(
        get: { object },
        set: { (written: Held) in
            if written !== object { _ = exchange(written) }
        },
        exchange: exchange)
}

/// `impl<T> BorrowMut<T> for &mut T`, `AsMut` and `DerefMut` of an object of the runtime's, which
/// Swift holds as the object, lent to generic code that writes through a `MutRef` of the target:
/// what is written into the place is taken by the object in place, as the caller holds it.
public enum LentExchanged<Held: ExchangedInPlace>: AsMutWitness, BorrowMutWitness, DerefMutWitness
where Held.Exchanged == Held {
    public typealias Value = Held
    public typealias Lent = MutRef<Held>
    public typealias Bound0 = Itself<Held>

    static func lent(_ value: MutRef<Held>) -> MutRef<Held> {
        let object = value.value
        return lentObject(object) { (replacing: Held) in object.replace(with: replacing) }
    }

    public static func asMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { lent(value) }

    public static func borrowMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { lent(value) }

    public static func derefMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { lent(value) }
}

/// `LentExchanged` of an iterator, of `Iter` or of a class of the runtime's own: the object takes
/// what is written into the place by swapping with it, field by field where it is of a class the
/// runtime holds as its own, and what replaced it holds its old contents.
public enum LentIter<Held: Iter<Item>, Item>: AsMutWitness, BorrowMutWitness, DerefMutWitness {
    public typealias Value = Held
    public typealias Lent = MutRef<Held>
    public typealias Bound0 = Itself<Held>

    static func lent(_ value: MutRef<Held>) -> MutRef<Held> {
        let object = value.value
        return lentObject(object) { (replacing: Held) in
            object.swap(with: replacing)
            return replacing
        }
    }

    public static func asMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { lent(value) }

    public static func borrowMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { lent(value) }

    public static func derefMut(_ value: MutRef<Held>) throws(Panic) -> MutRef<Held> { lent(value) }
}
