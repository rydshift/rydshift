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
