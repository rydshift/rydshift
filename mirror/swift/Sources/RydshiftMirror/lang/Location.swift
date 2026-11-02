/// `core::panic::Location`: where a panic began, as Rust reports it.
public struct Location: Sendable, Equatable {
    /// Its file: a literal of the generated code, or what an island reports of its own panic.
    enum File: Sendable, Equatable {
        case literal(StaticString)
        case received([UInt8])

        static func == (left: File, right: File) -> Swift.Bool {
            left.bytes == right.bytes
        }

        var bytes: [UInt8] {
            switch self {
            case .literal(let text): text.withUTF8Buffer { (buffer: UnsafeBufferPointer<UInt8>) in Array(buffer) }
            case .received(let bytes): bytes
            }
        }
    }

    let source: File
    let lineNumber: UInt32
    let columnNumber: UInt32

    public init(file: StaticString, line: UInt32, column: UInt32) {
        self.source = .literal(file)
        self.lineNumber = line
        self.columnNumber = column
    }

    /// The location an island's panic reports, its file as the island wrote it.
    init(received file: [UInt8], line: UInt32, column: UInt32) {
        self.source = .received(file)
        self.lineNumber = line
        self.columnNumber = column
    }

    /// The file's bytes, as `Location::file` gives them.
    var fileBytes: [UInt8] { source.bytes }

    public func file() -> Str {
        Str(bytes: fileBytes[...])
    }

    public func line() -> UInt32 { lineNumber }

    public func column() -> UInt32 { columnNumber }
}
