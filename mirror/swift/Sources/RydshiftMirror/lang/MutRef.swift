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
