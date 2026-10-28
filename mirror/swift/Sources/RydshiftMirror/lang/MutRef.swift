/// `&mut T`: a place the program changes through it. It reads and writes the place by the
/// closures it was made with, which capture the variable the place is in, so the place itself
/// is what changes. Rust keeps anything else from reaching the place while it is borrowed.
public struct MutRef<T> {
    let read: () -> T
    let write: (T) -> Void

    public init(get read: @escaping () -> T, set write: @escaping (T) -> Void) {
        self.read = read
        self.write = write
    }

    /// The value in the place, which assigning to replaces.
    public var value: T {
        get { read() }
        nonmutating set { write(newValue) }
    }
}

extension MutRef {
    /// A `&mut` of an unsized place made from one of a sized place, `&mut dyn FnMut()` of
    /// `&mut F`: it reads what `read` makes of the place. Rust assigns no value to an unsized
    /// place, so nothing writes through it.
    public static func unsized<Source>(
        _ source: MutRef<Source>, _ read: @escaping (Source) -> T
    ) -> MutRef<T> {
        MutRef(get: { read(source.value) }, set: { _ in })
    }
}
