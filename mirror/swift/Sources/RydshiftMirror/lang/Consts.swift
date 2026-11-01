/// A const parameter as a type: what a witness generic at one is handed, as Swift has no const
/// generics and a protocol's requirement takes no more than its own. Each constant a program
/// hands a witness is a caseless enum that gives it.
public protocol ConstValue {
    associatedtype Value
    static func value() -> Value
}
