/// `ToOwned` of a type whose borrow is `Value` and which `Owned` owns: `to_owned`, and the
/// `Borrow` of `Owned` as one, which `ToOwned` asks of what it makes.
public protocol ToOwnedWitness {
    associatedtype Value
    associatedtype Owned
    static func toOwned(_ value: Value) throws(Panic) -> Owned
    /// `to_owned` of `value`. Where a panic leaves part of an owned value made, `dropping`
    /// drops that part, as the guard of Rust's `to_owned` leaves it to that value's drop.
    static func toOwned(_ value: Value, _ dropping: ((Owned) throws(Panic) -> Void)?) throws(Panic) -> Owned
    static func borrow(_ owned: Owned) throws(Panic) -> Value
    /// The same, as the place of what `owned` lends.
    static func borrowLent(_ owned: MutRef<Owned>) throws(Panic) -> MutRef<Value>
    /// `clone_into` of `value` over what `target` refers to, where `dropping` drops what it
    /// writes over.
    static func cloneInto(
        _ value: Value, _ target: MutRef<Owned>, _ dropping: ((Owned) throws(Panic) -> Void)?
    ) throws(Panic)
}

/// The `Borrow` of what a `ToOwned` witness makes, required by Rust's `ToOwned::Owned`.
public enum OwnedBorrow<Owning: ToOwnedWitness>: BorrowWitness {
    public typealias Value = Owning.Owned
    public typealias Borrowed = Owning.Value

    public static func borrow(_ value: Owning.Owned) throws(Panic) -> Owning.Value {
        try Owning.borrow(value)
    }
}

extension ToOwnedWitness {
    public static func borrowLent(_ owned: MutRef<Owned>) throws(Panic) -> MutRef<Value> {
        RawPointers.lent(try borrow(owned.value))
    }

    /// An impl of the crate's cleans up its own partially made value as its translated body
    /// unwinds. Standard witnesses override this requirement where the runtime makes the value.
    public static func toOwned(
        _ value: Value, _ dropping: ((Owned) throws(Panic) -> Void)?
    ) throws(Panic) -> Owned {
        try toOwned(value)
    }

    /// The provided `clone_into`: what `to_owned` makes, written over the place.
    public static func cloneInto(
        _ value: Value, _ target: MutRef<Owned>, _ dropping: ((Owned) throws(Panic) -> Void)?
    ) throws(Panic) {
        let made = try toOwned(value, dropping)
        let replaced = target.value
        target.value = made
        try dropping?(replaced)
    }
}

/// `impl<T: Clone> ToOwned for T`: a clone, which a borrow of is the value.
public enum OwnedClone<Cloning: CloneWitness>: ToOwnedWitness {
    public typealias Value = Cloning.Value
    public typealias Owned = Cloning.Value

    public static func toOwned(_ value: Cloning.Value) throws(Panic) -> Cloning.Value {
        try toOwned(value, nil)
    }

    public static func toOwned(
        _ value: Cloning.Value, _ dropping: ((Cloning.Value) throws(Panic) -> Void)?
    ) throws(Panic) -> Cloning.Value {
        try Cloning.clone(value, at: StdLocations.current.library.toOwnedCloneValue)
    }

    public static func borrow(_ owned: Cloning.Value) -> Cloning.Value { owned }

    /// `target.clone_from(self)`, on the library's line.
    public static func cloneInto(
        _ value: Cloning.Value, _ target: MutRef<Cloning.Value>,
        _ dropping: ((Cloning.Value) throws(Panic) -> Void)?
    ) throws(Panic) {
        try Cloning.cloneFrom(target, value, at: StdLocations.current.library.toOwnedCloneIntoValue)
    }
}

/// `impl<T: Clone> ToOwned for [T]`: `to_vec`, a vector of each element's clone, which a borrow
/// of is its elements.
public enum OwnedSlice<Element, Cloning: CloneWitness, Items: TableItemsKind>: ToOwnedWitness
where Cloning.Value == Element {
    public typealias Value = ArraySlice<Element>
    public typealias Owned = Vec<Element>

    public static func toOwned(_ value: ArraySlice<Element>) throws(Panic) -> Vec<Element> {
        try toOwned(value, nil)
    }

    /// A clone that panics drops those made before it, each as a vector of it drops it.
    public static func toOwned(
        _ value: ArraySlice<Element>, _ dropping: ((Vec<Element>) throws(Panic) -> Void)?
    ) throws(Panic) -> Vec<Element> {
        let growth = VecGrowth(Items.self)
        guard let dropping else { return try Vec<Element>.cloned(value, Cloning.self, growth) }
        return try Vec<Element>.cloned(value, Cloning.self, growth) { (element: Element) throws(Panic) in
            try dropping(Vec(elements: [element], growth: growth))
        }
    }

    public static func borrow(_ owned: Vec<Element>) -> ArraySlice<Element> { owned.elements[...] }

    /// The vector cut to the slice's length, what is left cloned from the slice's first elements,
    /// and the rest cloned onto it.
    public static func cloneInto(
        _ value: ArraySlice<Element>, _ target: MutRef<Vec<Element>>,
        _ dropping: ((Vec<Element>) throws(Panic) -> Void)?
    ) throws(Panic) {
        let vector = target.value
        if vector.elements.count > value.count {
            let removed = Array(vector.elements[value.count...])
            vector.elements.removeLast(vector.elements.count - value.count)
            try dropping?(Vec(elements: removed, growth: vector.growth))
        }
        try vector.clonedInto(value, Cloning.self)
    }
}

/// `impl<T: Clone> ToOwned for [T]` of elements that are `Copy`: `to_vec` as `OwnedSlice`'s, and
/// `clone_into` the library's specialization for them, the vector cleared and the elements copied
/// onto it.
public enum OwnedCopies<Element, Cloning: CloneWitness, Items: TableItemsKind>: ToOwnedWitness
where Cloning.Value == Element {
    public typealias Value = ArraySlice<Element>
    public typealias Owned = Vec<Element>

    public static func toOwned(_ value: ArraySlice<Element>) throws(Panic) -> Vec<Element> {
        try OwnedSlice<Element, Cloning, Items>.toOwned(value, nil)
    }

    public static func toOwned(
        _ value: ArraySlice<Element>, _ dropping: ((Vec<Element>) throws(Panic) -> Void)?
    ) throws(Panic) -> Vec<Element> {
        try OwnedSlice<Element, Cloning, Items>.toOwned(value, dropping)
    }

    public static func borrow(_ owned: Vec<Element>) -> ArraySlice<Element> { owned.elements[...] }

    public static func cloneInto(
        _ value: ArraySlice<Element>, _ target: MutRef<Vec<Element>>,
        _ dropping: ((Vec<Element>) throws(Panic) -> Void)?
    ) throws(Panic) {
        let vector = target.value
        if !vector.elements.isEmpty {
            let removed = vector.elements
            vector.elements.removeAll(keepingCapacity: true)
            try dropping?(Vec(elements: removed, growth: vector.growth))
        }
        try vector.copiedInto(value)
    }
}
