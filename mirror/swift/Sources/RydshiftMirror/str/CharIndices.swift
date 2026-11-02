/// `str::char_indices`: the characters of UTF-8 text with the byte offset each starts at, from
/// either end. As Rust's, the offset of the front and the `Chars` it steps.
public final class CharIndices: Iter<(Swift.UInt, Unicode.Scalar)> {
    var frontOffset: Swift.UInt = 0
    let chars: Chars

    public init(_ text: Str) {
        chars = Chars(text)
    }

    /// A clone's: as far through the text as `original`.
    init(as original: CharIndices) {
        frontOffset = original.frontOffset
        chars = Chars(as: original.chars)
    }

    public typealias Item = (Swift.UInt, Unicode.Scalar)

    /// As Rust's: the front moves on by the bytes the character took.
    override public func next() throws(Panic) -> Item? {
        let before = chars.remaining
        guard let character = try chars.next() else { return nil }
        let index = frontOffset
        frontOffset += before - chars.remaining
        return (index, character)
    }

    /// As Rust's: the character starts where the bytes left before it end.
    override public func nextBack() throws(Panic) -> Item? {
        guard let character = try chars.nextBack() else { return nil }
        return (frontOffset + chars.remaining, character)
    }

    override public func sizeHint() throws(Panic) -> SizeHint {
        try chars.sizeHint()
    }

    override public func count() throws(Panic) -> Swift.UInt {
        try chars.count()
    }

    /// As Rust's, which takes the last from the back rather than walking the text.
    override public func last() throws(Panic) -> Item? {
        try nextBack()
    }

    /// `CharIndices::offset`: where the next character from the front starts, or the length of
    /// the text once none is left.
    public func offset() -> Swift.UInt {
        frontOffset
    }

    /// `CharIndices` derives `Clone`: its offset, and a clone of the `Chars` it steps.
    public enum Clone: CloneWitness {
        public typealias Value = CharIndices

        public static func clone(_ value: CharIndices, at location: Location) throws(Panic) -> CharIndices {
            CharIndices(as: value).dropsAs(value)
        }
    }
}
