#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif
import Testing

@testable import RydshiftMirror

/// A line of `rydshift_island/corpus.txt`: a name, a type and the bytes in hexadecimal.
private struct IslandCorpusLine {
    let name: Swift.String
    let type: Swift.String
    let intoHex: Swift.String
    let fromHex: Swift.String
}

/// Why the corpus could not be read.
private struct IslandCorpusFault: Error {
    let reason: Swift.String
}

/// The corpus both halves of the codec are held to, in the repository's `rydshift_island`.
private func islandCorpus() throws -> [IslandCorpusLine] {
    let here: Swift.String = #filePath
    var components = here.split(separator: "/", omittingEmptySubsequences: false)
    // This file, its test directory, `Tests`, the package's directory and `mirror`.
    components.removeLast(5)
    let path = (components + ["rydshift_island", "corpus.txt"]).joined(separator: "/")
    guard let file = fopen(path, "rb") else { throw IslandCorpusFault(reason: "cannot open \(path)") }
    var bytes: [UInt8] = []
    var chunk = [UInt8](repeating: 0, count: 4096)
    while true {
        let read = chunk.withUnsafeMutableBytes { (buffer: UnsafeMutableRawBufferPointer) in
            fread(buffer.baseAddress, 1, buffer.count, file)
        }
        if read == 0 { break }
        bytes.append(contentsOf: chunk[..<read])
    }
    let failed = ferror(file) != 0
    guard fclose(file) == 0, !failed else { throw IslandCorpusFault(reason: "cannot read \(path)") }
    var lines: [IslandCorpusLine] = []
    for line in Swift.String(decoding: bytes, as: UTF8.self).split(separator: "\n") where !line.hasPrefix("#") {
        let fields = line.split(separator: " ")
        guard fields.count == 4 else { throw IslandCorpusFault(reason: "a line is not four fields: \(line)") }
        lines.append(
            IslandCorpusLine(
                name: Swift.String(fields[0]), type: Swift.String(fields[1]),
                intoHex: Swift.String(fields[2]), fromHex: Swift.String(fields[3])))
    }
    return lines
}

/// `bytes` in hexadecimal, or `-` for none, as the corpus writes them.
private func islandHexOf(_ bytes: [UInt8]) -> Swift.String {
    if bytes.isEmpty { return "-" }
    return bytes.map { (byte: UInt8) in
        let digits = Swift.String(byte, radix: 16)
        return byte < 0x10 ? "0" + digits : digits
    }.joined()
}

/// The bytes `hex` writes, or none where it is not hexadecimal.
private func islandBytesOf(_ hex: Swift.String) -> [UInt8]? {
    if hex == "-" { return [] }
    let digits = Array(hex)
    guard digits.count.isMultiple(of: 2) else { return nil }
    var bytes: [UInt8] = []
    for start in stride(from: 0, to: digits.count, by: 2) {
        guard let byte = UInt8(Swift.String(digits[start..<start + 2]), radix: 16) else { return nil }
        bytes.append(byte)
    }
    return bytes
}

private func islandEncoded<Value>(_ codec: IslandCodec<Value>, _ value: Value) throws(Panic) -> [UInt8] {
    var writer = IslandWriter()
    try codec.encode(value, &writer)
    return writer.bytes
}

/// The one value `bytes` are, with none left over.
private func islandDecoded<Value>(_ codec: IslandCodec<Value>, _ bytes: [UInt8]) throws(Panic) -> Value {
    var reader = IslandReader(bytes: bytes)
    let value = try codec.decode(&reader)
    try reader.finish()
    return value
}

/// Whether what was read is `expected`.
private func islandEqual<Value: Equatable>(_ expected: Value) -> (Value) -> Swift.Bool {
    { (read: Value) in read == expected }
}

@Test(.stdLocations) func everyLineOfTheIslandCorpusCrossesAsItsBytes() throws {
    let corpus = try islandCorpus()
    var checked: [Swift.String] = []
    /// Checks the corpus line `name` against `value`, both ways.
    func crosses<Value>(
        _ name: Swift.String, _ type: Swift.String, _ codec: IslandCodec<Value>, _ value: Value,
        _ matches: (Value) -> Swift.Bool
    ) throws {
        let line = try #require(
            corpus.first { (line: IslandCorpusLine) in line.name == name && line.type == type },
            "the corpus has no `\(name)` of type `\(type)`")
        let bytes = try #require(islandBytesOf(line.fromHex), "`\(name)` is not hexadecimal")
        let written = try islandEncoded(codec, value)
        #expect(islandHexOf(written) == line.intoHex, "`\(name)` as bytes")
        let read = try islandDecoded(codec, bytes)
        #expect(matches(read), "`\(name)` from bytes")
        // The bytes of what was read say more than its equality does: a zero keeps its sign.
        let rewritten = try islandEncoded(codec, read)
        #expect(islandHexOf(rewritten) == line.intoHex, "`\(name)` read and written again")
        checked.append(name)
    }
    try crosses("byte", "u8", IslandCodecs.u8, 255, islandEqual(255))
    try crosses("negative", "i32", IslandCodecs.i32, -2, islandEqual(-2))
    try crosses("short", "i16", IslandCodecs.i16, Int16.min, islandEqual(Int16.min))
    try crosses("wide", "u64", IslandCodecs.u64, UInt64(1) << 63, islandEqual(UInt64(1) << 63))
    try crosses("signed_wide", "i64", IslandCodecs.i64, Int64.min, islandEqual(Int64.min))
    try crosses("widest", "u128", IslandCodecs.u128, UInt128.max - 1, islandEqual(UInt128.max - 1))
    try crosses("lowest", "i128", IslandCodecs.i128, Int128.min, islandEqual(Int128.min))
    try crosses("single", "f32", IslandCodecs.f32, 1.5, islandEqual(1.5))
    try crosses("negative_zero", "f64", IslandCodecs.f64, -0.0) { (read: Swift.Double) in
        read == 0 && read.sign == .minus
    }
    try crosses(
        "smallest", "f64", IslandCodecs.f64, Swift.Double.leastNonzeroMagnitude,
        islandEqual(Swift.Double.leastNonzeroMagnitude))
    try crosses("truth", "bool", IslandCodecs.bool, true, islandEqual(true))
    try crosses("falsehood", "bool", IslandCodecs.bool, false, islandEqual(false))
    try crosses("letter", "char", IslandCodecs.char, "\u{1F600}", islandEqual("\u{1F600}"))
    try crosses("null_letter", "char", IslandCodecs.char, "\0", islandEqual("\0"))
    try crosses(
        "text", "text", IslandCodecs.string, RustString(str("h\u{E9}llo \u{1F600}"))
    ) { (read: RustString) in read.bytes == Array("h\u{E9}llo \u{1F600}".utf8) }
    try crosses("empty_text", "text", IslandCodecs.string, RustString(str(""))) {
        (read: RustString) in read.bytes.isEmpty
    }
    try crosses(
        "bytes", "vec_u8", IslandCodecs.vec(IslandCodecs.u8),
        Vec(elements: [1, 2, 3], growth: VecGrowth(size: 1, align: 1))
    ) {
        (read: Vec<UInt8>) in read.elements == [1, 2, 3]
    }
    try crosses(
        "no_bytes", "vec_u8", IslandCodecs.vec(IslandCodecs.u8),
        Vec(elements: [], growth: VecGrowth(size: 1, align: 1))
    ) {
        (read: Vec<UInt8>) in read.elements.isEmpty
    }
    try crosses(
        "nested", "vec_vec_u16", IslandCodecs.vec(IslandCodecs.vec(IslandCodecs.u16)),
        Vec(
            elements: [
                Vec(elements: [1], growth: VecGrowth(size: 2, align: 2)),
                Vec(elements: [], growth: VecGrowth(size: 2, align: 2)),
                Vec(elements: [2, 3], growth: VecGrowth(size: 2, align: 2)),
            ], growth: VecGrowth(size: 24, align: 8))
    ) { (read: Vec<Vec<UInt16>>) in
        read.elements.map { (inner: Vec<UInt16>) in inner.elements } == [[1], [], [2, 3]]
    }
    try crosses(
        "pair", "tuple_i8_text", IslandCodecs.tuple(IslandCodecs.i8, IslandCodecs.string),
        (Int8(-1), RustString(str("a")))
    ) {
        (read: (Int8, RustString)) in read.0 == -1 && read.1.bytes == [97]
    }
    try crosses(
        "triple", "array_u16_3", IslandCodecs.array(IslandCodecs.u16, length: 3), [1, 2, 3], islandEqual([1, 2, 3]))
    try crosses("some", "option_u32", IslandCodecs.option(IslandCodecs.u32), 7, islandEqual(7))
    try crosses("none", "option_u32", IslandCodecs.option(IslandCodecs.u32), nil, islandEqual(nil))
    let nested = IslandCodecs.option(IslandCodecs.option(IslandCodecs.bool))
    try crosses("some_none", "option_option_bool", nested, .some(.none), islandEqual(.some(.none)))
    try crosses("some_some", "option_option_bool", nested, .some(.some(true)), islandEqual(.some(.some(true))))
    let outcome = IslandCodecs.result(IslandCodecs.u8, IslandCodecs.string)
    try crosses("ok", "result_u8_text", outcome, .ok(9)) { (read: RustResult<UInt8, RustString>) in
        if case .ok(9) = read { return true }
        return false
    }
    try crosses("err", "result_u8_text", outcome, .err(RustString(str("no")))) {
        (read: RustResult<UInt8, RustString>) in
        if case .err(let failure) = read { return failure.bytes == Array("no".utf8) }
        return false
    }
    try crosses("unit", "unit", IslandCodecs.unit, ()) { (read: Void) in true }
    try crosses("marker", "phantom_data", IslandCodecs.phantomData, PhantomData()) { (read: PhantomData) in true }
    try crosses(
        "texts", "vec_text", IslandCodecs.vec(IslandCodecs.string),
        Vec(
            elements: [RustString(str("")), RustString(str("\u{20AC}"))],
            growth: VecGrowth(size: 24, align: 8))
    ) { (read: Vec<RustString>) in
        read.elements.map { (text: RustString) in text.bytes } == [[], Array("\u{20AC}".utf8)]
    }
    // An ordered collection is written in order and built again without comparing a key.
    let trees = IslandCodecs.btreeMap(IslandCodecs.u8, IslandCodecs.string, keys: IslandOrdering(Ordered<UInt8>.self))
    let tree = BTreeMap<UInt8, RustString>.new(Ordered<UInt8>.self)
    _ = try tree.insert(2, RustString(str("")))
    _ = try tree.insert(1, RustString(str("a")))
    let treePairs = { (read: BTreeMap<UInt8, RustString>) in
        read.pairs.map { (pair: (UInt8, RustString)) in [pair.0] + pair.1.bytes }
    }
    try crosses("tree", "btreemap_u8_text", trees, tree) { (read: BTreeMap<UInt8, RustString>) in
        treePairs(read) == [[1, 97], [2]] && read.length == 2
    }
    try crosses("empty_tree", "btreemap_u8_text", trees, BTreeMap<UInt8, RustString>.new(Ordered<UInt8>.self)) {
        (read: BTreeMap<UInt8, RustString>) in read.length == 0
    }
    let set = BTreeSet<UInt16>.new(Ordered<UInt16>.self)
    _ = try set.insert(3)
    _ = try set.insert(1)
    try crosses("set", "btreeset_u16", IslandCodecs.btreeSet(IslandCodecs.u16, keys: IslandOrdering(Ordered<UInt16>.self)), set) {
        (read: BTreeSet<UInt16>) in read.map.pairs.map { (pair: (UInt16, ())) in pair.0 } == [1, 3]
    }
    // A path is the runtime's vector of its bytes.
    let paths = IslandCodecs.vec(IslandCodecs.u8)
    try crosses("path", "pathbuf", paths, Vec(elements: [0x61, 0x2F, 0x62], growth: VecGrowth(size: 1, align: 1))) {
        (read: Vec<UInt8>) in read.elements == [0x61, 0x2F, 0x62] && read.cap == 3
    }
    try crosses("unspoken_path", "pathbuf", paths, Vec(elements: [0xFF, 0x2F], growth: VecGrowth(size: 1, align: 1))) {
        (read: Vec<UInt8>) in read.elements == [0xFF, 0x2F]
    }
    // A `Cow` is which it is, then what it borrows or owns.
    let cows = IslandCodecs.cow(IslandCodecs.text, IslandCodecs.string)
    try crosses("borrowed_cow", "cow_text", cows, .Borrowed(str("ab"))) { (read: Cow<Str, RustString>) in
        read.isBorrowed && CowText.text(read).bytes.elementsEqual("ab".utf8)
    }
    try crosses("owned_cow", "cow_text", cows, .Owned(RustString(str("ab")))) { (read: Cow<Str, RustString>) in
        read.isOwned && CowText.text(read).bytes.elementsEqual("ab".utf8)
    }
    // A box crosses as what it holds.
    try crosses("boxed_text", "box_text", IslandCodecs.box(IslandCodecs.text), Box(str("ab"))) {
        (read: Box<Str>) in read.value.bytes.elementsEqual("ab".utf8)
    }
    try crosses("boxed_slice", "box_slice_u16", IslandCodecs.box(IslandCodecs.slice(IslandCodecs.u16)), Box([1, 2][...])) {
        (read: Box<ArraySlice<UInt16>>) in read.value == [1, 2]
    }
    try crosses("range", "range_u32", IslandCodecs.range(IslandCodecs.u32), RustRange<UInt32>(3, 7)) {
        (read: RustRange<UInt32>) in read.start == 3 && read.end == 7
    }
    try crosses("less", "ordering", IslandCodecs.ordering, .Less) { (read: Ordering) in read == .Less }
    try crosses("greater", "ordering", IslandCodecs.ordering, .Greater) { (read: Ordering) in read == .Greater }
    try crosses("status", "exit_code", IslandCodecs.exitCode, ExitCode.from(42)) { (read: ExitCode) in read == ExitCode.from(42) }
    try crosses("failure", "exit_code", IslandCodecs.exitCode, .FAILURE) { (read: ExitCode) in read == .FAILURE }
    let short = Ipv4Addr.new(10, 0, 0, 1)
    let long = Ipv6Addr.new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1)
    let pause = RustDuration(secs: 3, nanos: 250_000_000)
    try crosses("pause", "duration", IslandCodecs.duration, pause) { (read: RustDuration) in read == pause }
    try crosses("address", "ip_addr", IslandCodecs.ipAddr, .v4(short)) { (read: IpAddr) in read == .v4(short) }
    try crosses("long_address", "ip_addr", IslandCodecs.ipAddr, .v6(long)) { (read: IpAddr) in read == .v6(long) }
    let socket = SocketAddr.v4(.new(short, 8080))
    try crosses("socket", "socket_addr", IslandCodecs.socketAddr, socket) { (read: SocketAddr) in read == socket }
    let longSocket = SocketAddr.v6(.new(long, 443, 7, 2))
    try crosses("long_socket", "socket_addr", IslandCodecs.socketAddr, longSocket) { (read: SocketAddr) in
        read == longSocket
    }
    let list = LinkedList<UInt8>()
    list.pushBack(1)
    list.pushBack(2)
    try crosses("list", "linked_list_u8", IslandCodecs.linkedList(IslandCodecs.u8), list) {
        (read: LinkedList<UInt8>) in read.elements == [1, 2]
    }
    let heaping = IslandHeaping(Ordered<UInt8>.Comparing.self)
    let heap = heaping.made(Vec(elements: [3, 1], growth: VecGrowth(size: 1, align: 1), cap: 4))
    try crosses("heap", "binary_heap_u8", IslandCodecs.binaryHeap(IslandCodecs.u8, keys: heaping), heap) {
        (read: BinaryHeap<UInt8>) in read.values == [3, 1] && read.data.cap == 4
    }
    try crosses("reversed", "reverse_u8", IslandCodecs.reverse(IslandCodecs.u8), Reverse(7)) {
        (read: Reverse<UInt8>) in read._0 == 7
    }
    let bounds = IslandCodecs.bound(IslandCodecs.u8)
    try crosses("excluded", "bound_u8", bounds, .Excluded(5)) { (read: Bound<UInt8>) in
        if case .Excluded(5) = read { return true }
        return false
    }
    try crosses("unbounded", "bound_u8", bounds, .Unbounded) { (read: Bound<UInt8>) in
        !read.isIncluded && !read.isExcluded
    }
    try crosses("from", "range_from_u8", IslandCodecs.rangeFrom(IslandCodecs.u8, .checked), RustRangeFrom(4, .checked)) {
        (read: RustRangeFrom<UInt8>) in read.start == 4
    }
    try crosses(
        "wide_tuple", "tuple_u8_8",
        IslandCodecs.tuple(
            IslandCodecs.u8, IslandCodecs.u8, IslandCodecs.u8, IslandCodecs.u8, IslandCodecs.u8, IslandCodecs.u8,
            IslandCodecs.u8, IslandCodecs.u8),
        (UInt8(1), UInt8(2), UInt8(3), UInt8(4), UInt8(5), UInt8(6), UInt8(7), UInt8(8))
    ) { (read: (UInt8, UInt8, UInt8, UInt8, UInt8, UInt8, UInt8, UInt8)) in
        [read.0, read.1, read.2, read.3, read.4, read.5, read.6, read.7] == [1, 2, 3, 4, 5, 6, 7, 8]
    }
    #expect(checked == corpus.map { (line: IslandCorpusLine) in line.name }, "a line of the corpus is checked by no half")
}

@Test(.stdLocations) func islandWideIntegersKeepEveryBit() throws {
    let signed: [Int128] = [0, 1, -1, Int128(1) << 64, -(Int128(1) << 64), Int128.max, Int128.min]
    for value in signed {
        #expect(try islandDecoded(IslandCodecs.i128, try islandEncoded(IslandCodecs.i128, value)) == value)
    }
    let unsigned: [UInt128] = [0, 1, UInt128(UInt64.max), UInt128(1) << 64, UInt128.max]
    for value in unsigned {
        #expect(try islandDecoded(IslandCodecs.u128, try islandEncoded(IslandCodecs.u128, value)) == value)
    }
}

@Test(.stdLocations) func islandBytesGrowAsTheyAreWritten() throws {
    let long = str(Swift.String(repeating: "\u{1F600}", count: 5000))
    #expect(try islandDecoded(IslandCodecs.text, try islandEncoded(IslandCodecs.text, long)) == long)
    let many = (0..<70_000).map { (index: Swift.Int) in UInt16(truncatingIfNeeded: index) }
    let codec = IslandCodecs.slice(IslandCodecs.u16)
    #expect(Array(try islandDecoded(codec, try islandEncoded(codec, many[...]))) == many)
    // A byte order mark is a character like any other in a Rust string.
    let marked = str("\u{FEFF}marked")
    #expect(try islandDecoded(IslandCodecs.text, try islandEncoded(IslandCodecs.text, marked)) == marked)
}

@Test(.stdLocations) func islandOwnedValuesKeepTheirCapacityAndLayout() throws {
    let vector = try islandDecoded(
        IslandCodecs.vec(IslandCodecs.u16),
        islandBytesOf("02000000010002000a0000000000000002000000000000000200000000000000") ?? [])
    #expect(vector.elements == [1, 2])
    #expect(vector.capacity == 10)
    #expect(vector.growth.element == RustLayout(size: 2, align: 2))
    #expect(islandHexOf(try islandEncoded(IslandCodecs.vec(IslandCodecs.u16), vector))
        == "02000000010002000a0000000000000002000000000000000200000000000000")

    let text = try islandDecoded(
        IslandCodecs.string, islandBytesOf("02000000c3a90c00000000000000") ?? [])
    #expect(text.bytes == Array("é".utf8))
    #expect(text.capacity == 12)
}

@Test(.stdLocations) func islandVariantsAreNumbered() throws {
    var writer = Island.begin()
    writer.variant(3)
    writer.variant(UInt32.max)
    var reader = IslandReader(bytes: writer.bytes)
    let first = try reader.variant()
    let second = try reader.variant()
    #expect(first == 3)
    #expect(second == UInt32.max)
    try reader.finish()
}

@Test(.stdLocations) func islandHandlesCrossAsTheIslandsAddress() throws {
    let handle = IslandHandle(address: 0x0102)
    #expect(islandHexOf(try islandEncoded(IslandCodecs.handle, handle)) == "0201000000000000")
    #expect(try islandDecoded(IslandCodecs.handle, [2, 1, 0, 0, 0, 0, 0, 0]) == handle)
}

@Test(.stdLocations) func islandSlicesOfKeptValuesCrossAsWhereTheirElementsAreAndHowMany() throws {
    let elements = IslandElements(start: 0x0102, length: 3)
    #expect(
        islandHexOf(try islandEncoded(IslandCodecs.handleElements, elements))
            == "02010000000000000300000000000000")
    #expect(
        try islandDecoded(
            IslandCodecs.handleElements, [2, 1, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0])
            == elements)
}

@Test(.stdLocations) func islandValuesOnlyAPointerKnowsTheSizeOfCrossAsTheirAddressAndMetadata() throws {
    let handle = IslandWideHandle(address: 0x0102, extent: 6)
    #expect(
        islandHexOf(try islandEncoded(IslandCodecs.wideHandle, handle))
            == "02010000000000000600000000000000")
    #expect(
        try islandDecoded(
            IslandCodecs.wideHandle, [2, 1, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0])
            == handle)
}

/// Whether an exit test's process wrote `message` to standard error as it ended: what broke a
/// contract the program has no panic for.
func endedWith(_ result: ExitTest.Result?, _ message: Swift.String) -> Swift.Bool {
    guard let result else { return false }
    return Swift.String(decoding: result.standardErrorContent, as: UTF8.self).contains(message)
}

@Test(.stdLocations) func islandAnswersThatEndEarlyOrRunOnEndTheProcess() async {
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.u32, [1, 2, 3])
        }
        #expect(endedWith(ended, "the island's answer ends inside a value"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.u8, [])
        }
        #expect(endedWith(ended, "the island's answer ends inside a value"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.i128, [UInt8](repeating: 0, count: 15))
        }
        #expect(endedWith(ended, "the island's answer ends inside a value"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.text, [5, 0, 0, 0, 0x61, 0x62, 0x63])
        }
        #expect(endedWith(ended, "the island's answer ends inside a value"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.vec(IslandCodecs.u8), [0xFF, 0xFF, 0xFF, 0xFF, 1])
        }
        #expect(endedWith(ended, "the island's answer ends inside a value"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.array(IslandCodecs.u16, length: 2), [1, 0, 2])
        }
        #expect(endedWith(ended, "the island's answer ends inside a value"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.u8, [1, 2])
        }
        #expect(endedWith(ended, "1 bytes are left after the last value of the island's answer"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.unit, [0, 0, 0])
        }
        #expect(endedWith(ended, "3 bytes are left after the last value of the island's answer"))
    }
}

@Test(.stdLocations) func islandBytesThatAreNoValueOfTheTypeEndTheProcess() async {
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.bool, [2])
        }
        #expect(endedWith(ended, "the byte 2 of the island's answer is not a bool"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.char, [0, 0xD8, 0, 0])
        }
        #expect(endedWith(ended, "0xd800 in the island's answer is not a char"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.char, [0, 0, 0x11, 0])
        }
        #expect(endedWith(ended, "0x110000 in the island's answer is not a char"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.text, [2, 0, 0, 0, 0xC3, 0x28])
        }
        #expect(endedWith(ended, "the island's answer holds text that is not UTF-8"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.option(IslandCodecs.u8), [2, 0])
        }
        #expect(endedWith(ended, "the byte 2 of the island's answer names no case of an Option"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(IslandCodecs.result(IslandCodecs.u8, IslandCodecs.u8), [7, 0])
        }
        #expect(endedWith(ended, "the byte 7 of the island's answer names no case of a Result"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandEncoded(IslandCodecs.array(IslandCodecs.u8, length: 3), [1, 2])
        }
        #expect(endedWith(ended, "an array of 2 elements crosses where one of 3 does"))
    }
}

@Test(.stdLocations) func islandFormattersCrossAsTheirOptions() async throws {
    #expect(islandHexOf(try islandEncoded(Island.formatter, Formatter(ByteSink()))) == "20000000" + "00000000000000")
    let formatter = Formatter(ByteSink())
    formatter.fill = "*"
    formatter.align = .center
    formatter.signPlus = true
    formatter.alternate = true
    formatter.zeroPad = true
    formatter.width = 5
    formatter.precision = 0x0102
    formatter.debugHex = .upper
    #expect(
        islandHexOf(try islandEncoded(Island.formatter, formatter))
            == "2a000000" + "03" + "01" + "01" + "01" + "010500" + "010201" + "02")
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            let wide = Formatter(ByteSink())
            wide.width = 70_000
            _ = try islandEncoded(Island.formatter, wide)
        }
        #expect(endedWith(ended, "a width or a precision of 70000 is more than a formatter can be told"))
    }
    do {
        let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
            _ = try islandDecoded(Island.formatter, [])
        }
        #expect(endedWith(ended, "a formatter lent to an island does not come back from it"))
    }
}

@Test(.stdLocations) func islandFormattedTextIsWrittenWhereTheFormatterWrites() throws {
    let sink = ByteSink()
    try Island.formatted(Formatter(sink), str("value"))
    #expect(sink.bytes == Array("value".utf8))
    // Inside `{:#?}` each line is indented as a nested value's.
    let padded = ByteSink()
    try Island.formatted(Formatter(PadAdapter(padded)), str("x {\n    y\n}"))
    #expect(Swift.String(decoding: padded.bytes, as: UTF8.self) == "    x {\n        y\n    }")
}
