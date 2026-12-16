// How generic code measures a value of an unsized type it is handed that ends in a trait object,
// a slice or text inside structs: what the value holds there, reached through the structs' and
// tuples' stored properties by reflection and through the standard holders' accessors, laid after
// the part of each type around it before it, as `size_of_val` lays it.

/// How a value reaches its unsized part: a stored property by its name, or what a standard type
/// holds it in (a cell, a lock, a buffered stream).
public enum MeasureStep {
    case field(Swift.String)
    case held
}

/// A standard type that holds what follows it in a measured value, behind an accessor reflection
/// does not see.
protocol HeldPart {
    var heldPart: Any { get }
}

extension Cell: HeldPart { var heldPart: Any { value } }
extension RefCell: HeldPart { var heldPart: Any { value } }
extension Mutex: HeldPart { var heldPart: Any { value } }
extension RwLock: HeldPart { var heldPart: Any { value } }
extension BufReader: HeldPart { var heldPart: Any { inner } }
extension BufWriter: HeldPart { var heldPart: Any { inner } }
extension LineWriter: HeldPart { var heldPart: Any { inner.inner } }

/// A slice's elements, however it is held.
protocol ElementCount {
    var elementCount: Swift.Int { get }
}

extension ArraySlice: ElementCount { var elementCount: Swift.Int { count } }
extension Array: ElementCount { var elementCount: Swift.Int { count } }
extension MutSlice: ElementCount { var elementCount: Swift.Int { count } }

/// The unsized part of a value: a trait object, text, bytes, or a slice of elements of a layout.
public enum UnsizedTail {
    case object
    case text
    case bytes
    case slice(RustLayout)
}

extension TypeLayoutKind {
    /// The layout of a value of the type, unsized, which lies partly in what the value holds:
    /// none where the type is sized, or its layout is all of it.
    public static func measured(_ value: Any) -> RustLayout? { nil }
}

extension RustLayout {
    /// The layout of `value`, of a type generic code is handed `Kind` of: measured where the type
    /// is unsized and its layout says how.
    public static func ofValue<Value, Kind: TypeLayoutKind>(_ value: Value, _ kind: Kind.Type) -> RustLayout {
        kind.measured(value) ?? ofValue(value, kind.rust)
    }

    /// The layout of `value`, whose unsized part `steps` reach, laid after each of `prefixes`,
    /// outermost first: where the part starts, the alignment of the type around it without it,
    /// and what a `repr(packed)` caps its alignment at, 0 for none.
    public static func measuring(
        _ value: Any, _ steps: [MeasureStep], _ prefixes: [(Swift.UInt, Swift.UInt, Swift.UInt)],
        _ tail: UnsizedTail
    ) -> RustLayout {
        var held = value
        for step in steps {
            switch step {
            case .field(let name): held = part(of: held, named: name)
            case .held:
                guard let holder = held as? any HeldPart else {
                    fatalError("rydshift: a measured value without the holder its type has")
                }
                held = holder.heldPart
            }
        }
        var laid = tailLayout(held, tail)
        for (offset, align, packed) in prefixes.reversed() {
            laid = enclosing(laid, offset, align, packed)
        }
        return laid
    }

    private static func part(of held: Any, named name: Swift.String) -> Any {
        guard let child = Mirror(reflecting: held).children.first(where: { $0.label == name }) else {
            fatalError("rydshift: a measured value without the part its type holds: \(name)")
        }
        return child.value
    }

    private static func tailLayout(_ held: Any, _ tail: UnsizedTail) -> RustLayout {
        switch tail {
        case .object:
            guard let object = held as? any DynamicLayout else {
                fatalError("rydshift: a measured trait object without the layout it was made of")
            }
            return object.rustLayout()
        case .text:
            guard let text = held as? Str else { fatalError("rydshift: measured text that is not text") }
            return RustLayout(size: Swift.Int(text.len), align: 1)
        case .bytes:
            guard let bytes = held as? Vec<UInt8> else { fatalError("rydshift: measured bytes that are not bytes") }
            return RustLayout(size: Swift.Int(bytes.len), align: 1)
        case .slice(let element):
            guard let elements = held as? any ElementCount else {
                fatalError("rydshift: a measured slice that is not one")
            }
            return unsized(element, Swift.UInt(elements.elementCount))
        }
    }
}
