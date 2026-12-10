import Synchronization

/// A slice the island borrows where the program holds it: the island is linked into the program
/// and shares its memory, so its export is handed where the elements start and how many there
/// are. Rust keeps what a slice borrows from changing until the call returns, and what a mutable
/// one borrows from being reached otherwise.
extension Island {
    /// `&[T]`: the elements of a view, which are contiguous.
    public static func lendSlice<Element, Answer>(
        _ slice: ArraySlice<Element>, _ body: (UnsafePointer<Element>?, Swift.UInt) -> Answer
    ) -> Answer {
        slice.withUnsafeBufferPointer { (buffer: UnsafeBufferPointer<Element>) -> Answer in
            body(buffer.baseAddress, Swift.UInt(buffer.count))
        }
    }

    /// `&[char]`: each element its scalar value in four bytes, as Rust's `char` holds it.
    public static func lendChars<Answer>(
        _ slice: ArraySlice<Unicode.Scalar>,
        _ body: (UnsafePointer<Swift.UInt32>?, Swift.UInt) -> Answer
    ) -> Answer {
        slice.withUnsafeBufferPointer { (buffer: UnsafeBufferPointer<Unicode.Scalar>) -> Answer in
            buffer.withMemoryRebound(to: Swift.UInt32.self) {
                (values: UnsafeBufferPointer<Swift.UInt32>) -> Answer in
                body(values.baseAddress, Swift.UInt(values.count))
            }
        }
    }

    /// `&str`: its UTF-8 bytes.
    public static func lendText<Answer>(
        _ text: Str, _ body: (UnsafePointer<Swift.UInt8>?, Swift.UInt) -> Answer
    ) -> Answer {
        lendSlice(text.bytes, body)
    }

    /// `&mut [T]`: the elements of what holds them, which the island changes in place.
    public static func lendMutSlice<Element, Answer>(
        _ slice: MutSlice<Element>, _ body: (UnsafeMutablePointer<Element>?, Swift.UInt) -> Answer
    ) -> Answer {
        slice.inPlace { (buffer: UnsafeMutableBufferPointer<Element>) -> Answer in
            body(buffer.baseAddress, Swift.UInt(buffer.count))
        }
    }

    /// `&mut [char]`: the same, each element its scalar value. What the island writes there is a
    /// `char`, so a scalar value too.
    public static func lendMutChars<Answer>(
        _ slice: MutSlice<Unicode.Scalar>,
        _ body: (UnsafeMutablePointer<Swift.UInt32>?, Swift.UInt) -> Answer
    ) -> Answer {
        slice.inPlace { (buffer: UnsafeMutableBufferPointer<Unicode.Scalar>) -> Answer in
            buffer.withMemoryRebound(to: Swift.UInt32.self) {
                (values: UnsafeMutableBufferPointer<Swift.UInt32>) -> Answer in
                body(values.baseAddress, Swift.UInt(values.count))
            }
        }
    }
}

extension MutSlice {
    /// Runs `body` on its elements where they are: in what holds them in a program of one thread,
    /// and otherwise in a copy written back under the elements' lock once `body` ends, as `body`
    /// runs the program's code while another thread may reach other elements of what holds them.
    func inPlace<Answer>(_ body: (UnsafeMutableBufferPointer<Subject>) -> Answer) -> Answer {
        guard SharedElements.threaded.load(ordering: .acquiring) else {
            let bounds = start..<(start + count)
            return update { (all: inout [Subject]) -> Answer in
                all.withUnsafeMutableBufferPointer {
                    (buffer: inout UnsafeMutableBufferPointer<Subject>) -> Answer in
                    body(UnsafeMutableBufferPointer(rebasing: buffer[bounds]))
                }
            }
        }
        return lend { (held: inout [Subject]) -> Answer in
            held.withUnsafeMutableBufferPointer {
                (buffer: inout UnsafeMutableBufferPointer<Subject>) -> Answer in
                body(buffer)
            }
        }
    }
}
