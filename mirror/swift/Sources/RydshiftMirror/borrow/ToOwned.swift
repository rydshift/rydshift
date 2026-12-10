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
    /// An impl of the crate's cleans up its own partially made value as its translated body
    /// unwinds. Standard witnesses override this requirement where the runtime makes the value.
    public static func toOwned(
        _ value: Value, _ dropping: ((Owned) throws(Panic) -> Void)?
    ) throws(Panic) -> Owned {
        try toOwned(value)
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
}
