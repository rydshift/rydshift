// The codec of borrowed text of the operating system or a path, which the runtime holds as the
// vector of its bytes: its bytes, as a slice is. An owned one crosses as the vector it is.

extension IslandCodecs {
    /// `&OsStr` or `&Path`.
    public static var osBytes: IslandCodec<Vec<UInt8>> {
        IslandCodec(
            encode: { (value: Vec<UInt8>, writer: inout IslandWriter) throws(Panic) in
                try writer.length(value.elements.count)
                writer.raw(value.elements[...])
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Vec<UInt8> in
                let length = try reader.length()
                return Vec(elements: Array(try reader.take(length)), growth: VecGrowth(size: 1, align: 1))
            })
    }
}
