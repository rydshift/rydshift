import Testing

@testable import RydshiftMirror

/// A caller's `Clone` of a text that tells it ran by what it gives.
private enum MarkedClone: CloneWitness {
    static func clone(_ value: Swift.String, at location: Location) throws(Panic) -> Swift.String {
        value + "+"
    }
}

/// A caller's `Debug` of a text, written as it is.
private enum TextDebug: DebugWitness {
    static func fmt(_ value: Swift.String, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try formatter.writeStr(Str(bytes: ArraySlice(Array("text \(value)".utf8))))
    }
}

/// A caller's `Default` of a text.
private enum TextDefault: DefaultWitness {
    static func `default`() throws(Panic) -> Swift.String { "7" }
}

/// The two forms of one type the code handing a view registers: the caller's text, and a
/// sequence of its characters as another side holds it.
private func registered() {
    CrossedViews.register([Character].self, Swift.String.self) { (held: [Character]) -> Swift.String in
        Swift.String(held)
    }
    CrossedViews.register(Swift.String.self, [Character].self) { (text: Swift.String) -> [Character] in
        Array(text)
    }
}

/// A form's `Clone` is the caller's, of the value crossed to the caller's form, crossed back.
@Test(.stdLocations) func aConvertedCloneClonesByTheCallersImpl() throws {
    registered()
    let cloned = try ConvertedClone<MarkedClone, [Character]>.clone(Array("ab"), at: StdLocations.current.library.fnCall)
    #expect(cloned == Array("ab+"))
}

/// A form's `Debug` writes the value as the caller's impl writes the caller's form of it.
@Test(.stdLocations) func aConvertedDebugWritesByTheCallersImpl() throws {
    registered()
    let sink = ByteSink()
    _ = try ConvertedDebug<TextDebug, [Character]>.fmt(Array("cd"), Formatter(sink))
    #expect(Swift.String(decoding: sink.bytes, as: UTF8.self) == "text cd")
}

/// A form's `Default` is what the caller's impl makes, crossed to it.
@Test(.stdLocations) func aConvertedDefaultMakesByTheCallersImpl() throws {
    registered()
    #expect(try ConvertedDefault<TextDefault, [Character]>.default() == Array("7"))
}

/// A caller's `ToOwned` of a text that tells it ran by what it owns.
private enum MarkedToOwned: ToOwnedWitness {
    static func toOwned(_ value: Swift.String) throws(Panic) -> Swift.String { value + "!" }

    static func toOwned(
        _ value: Swift.String, _ dropping: ((Swift.String) throws(Panic) -> Void)?
    ) throws(Panic) -> Swift.String {
        value + "!"
    }

    static func borrow(_ owned: Swift.String) throws(Panic) -> Swift.String { owned }
}

/// A caller's `AsRef<[T]>` of a text: its characters.
private enum TextCharacters: AsRefWitness {
    static func asRef(_ value: Swift.String) throws(Panic) -> [Character] { Array(value) }
}

/// A form's `ToOwned` owns by the caller's impl, of the value crossed to the caller's form.
@Test(.stdLocations) func aConvertedToOwnedOwnsByTheCallersImpl() throws {
    registered()
    #expect(try ConvertedToOwned<MarkedToOwned, [Character]>.toOwned(Array("ef")) == Array("ef!"))
}

/// A caller's `Any` of a text.
private enum TextAny: AnyWitness {
    typealias Value = Swift.String

    static func typeId() -> TypeId { TypeId(low: 7, high: 9) }
}

/// A form's `Any` is the identity of the caller's type.
@Test(.stdLocations) func aConvertedAnyIsTheCallersIdentity() throws {
    registered()
    let identity = ConvertedAny<TextAny, [Character]>.typeId(of: Array("g"))
    #expect(identity == TypeId(low: 7, high: 9))
}

/// A form's `AsRef<[T]>` views the caller's elements, each crossed as the code handing the view
/// registered.
@Test(.stdLocations) func aConvertedAsRefViewsTheCallersElementsCrossed() throws {
    registered()
    CrossedViews.register(Character.self, Swift.String.self) { (character: Character) -> Swift.String in
        Swift.String(character)
    }
    let viewed = try ConvertedAsRef<TextCharacters, [Character], Swift.String>.asRef(Array("hi"))
    #expect(Array(viewed) == ["h", "i"])
}
