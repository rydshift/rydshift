// A trait object knows the layout of the value it was made of, which `size_of_val` and
// `align_of_val` read of it: its type, unsized, has no size of its own.

/// A trait object, which carries the layout of the value it was made of.
public protocol DynamicLayout {
    func rustLayout() -> RustLayout
}

extension RustLayout {
    /// The layout of `value`, of a type generic code is handed `layout` of: the value's own where
    /// the type is a trait object's, unsized and so of no size of its own, and the value is the
    /// object.
    public static func ofValue<Value>(_ value: Value, _ layout: RustLayout) -> RustLayout {
        if layout.size == 0, let object = value as? any DynamicLayout {
            return object.rustLayout()
        }
        return layout
    }
}
