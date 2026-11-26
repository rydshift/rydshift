/// The forms of a value of a parameter a trait erases: an object's witness of the trait, which
/// generic code holds the object by, writes what the object gives at the form the trait's
/// protocol writes, which the object's form is wherever generic code holds it so.
public enum ErasedForms {
    /// `value` as `form`, which it is.
    public static func same<Value, Form>(_ value: Value, as form: Form.Type) -> Form {
        guard let same = value as? Form else {
            fatalError("rydshift: an object's witness of a trait that erases a parameter held at another form of it")
        }
        return same
    }
}

/// The view of an object whose trait erases a parameter its iterator gives as its items: `View`'s
/// iterator, each item at `Form`, the form the trait's protocol writes, which it is wherever
/// generic code holds the object by the trait.
public enum FormedItemsView<View: IteratorObjectView, Form>: IteratorObjectView {
    public typealias Value = View.Value
    public typealias Item = Form

    static func formed(_ iterator: Iter<View.Item>) -> Iter<Form> {
        if let same = iterator as? Iter<Form> { return same }
        return iterator.crossedItems(
            { (item: View.Item) -> Form in ErasedForms.same(item, as: Form.self) },
            { (item: Form) -> View.Item in ErasedForms.same(item, as: View.Item.self) })
    }

    public static func held(_ object: Value) -> Iter<Form> {
        formed(View.held(object))
    }

    public static func owning(_ object: Value) -> Iter<Form> {
        formed(View.owning(object))
    }
}
