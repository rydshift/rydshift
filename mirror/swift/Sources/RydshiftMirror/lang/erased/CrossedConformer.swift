// The conformer a trait object of a program's crate crosses a call to generic code as, where the
// two sides hold a closure the object names otherwise: it holds the original object, which
// crossing the conformer back to the original's side gives, so an object crossed there and back
// is the one it was, not a conformer of a conformer, however often it crosses, as an object a
// view of a place holds does as each change of the view is made its source's.

/// A crossed conformer, which holds the object it was made of.
public protocol CrossedConformer {
    /// The object the conformer was made of.
    var crossedOriginal: Any { get }
}

/// How an object of a trait of a program's crate crosses to the other side of a call.
public enum CrossedObject {
    /// `value` as the other side holds it: the object a crossed conformer was made of, where it is
    /// one of an object of that side's, and otherwise what `made` makes of it.
    @inlinable
    public static func made<Object, Original>(_ value: Object, _ made: (Object) -> Original) -> Original {
        if let original = (value as? any CrossedConformer)?.crossedOriginal as? Original { return original }
        return made(value)
    }
}
