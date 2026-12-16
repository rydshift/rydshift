/// What Rust's sorts read of the element type, which decides how they compare: its size in bytes,
/// whether it is `Copy`, and whether it is `Freeze` (holds no interior mutability outside a
/// pointer). The compiler writes it from the type's layout in the program.
public struct SortLayout: Sendable {
    public let size: Swift.Int
    public let copy: Swift.Bool
    public let freeze: Swift.Bool

    public init(size: Swift.Int, copy: Swift.Bool, freeze: Swift.Bool) {
        self.size = size
        self.copy = copy
        self.freeze = freeze
    }
}

/// A sort's layout as a type: what a witness that sorts is handed in place of the value a call is.
/// It says what composing a type built of it reads too (`layout/`).
public protocol SortLayoutKind {
    static var layout: SortLayout { get }
    static var rust: RustLayout { get }
}

/// The layout of a type generic code is handed, as a type: what its sorts read, whether it has no
/// drop glue, which `mem::needs_drop` reads, the type's name, which `PhantomData`'s `Debug`
/// writes, and its identity, which `Any` gives. The generated code declares one for each type it
/// knows and one for each it composes from what it is handed.
public protocol TypeLayoutKind: SortLayoutKind, TypeName, TypeIdentity {
    static var dropFree: Swift.Bool { get }
    static var discriminant: DiscriminantLayout { get }
    static func measured(_ value: Any) -> RustLayout?
}

extension TypeLayoutKind {
    public static var discriminant: DiscriminantLayout { .zero }
}

extension SortLayout {
    /// A composed type's name, of its pieces, as rustc writes it.
    public static func joinedName(_ pieces: [Str]) -> Str {
        Str(bytes: pieces.flatMap { (piece: Str) in piece.bytes }[...])
    }
}

/// `SMALL_SORT_GENERAL_SCRATCH_LEN`: what the general small sort needs beside the slice.
let smallSortGeneralScratchLength = 48

/// Below this many elements every sort is an insertion sort.
let alwaysInsertionSortLength = 20

let maxStackArraySize = 4096
let smallSortNetworkScratchLength = 32
let maxBranchlessPartitionSize = 96

/// How a sort finishes a short run: the small sort it calls, and the longest run it is for.
enum SmallSort {
    case insertion
    case general
    case network

    var threshold: Swift.Int {
        switch self {
        case .insertion: 16
        case .general, .network: 32
        }
    }

    /// `StableSmallSortTypeImpl`: the general small sort for a `Freeze` type.
    static func stable(_ layout: SortLayout) -> SmallSort {
        layout.freeze ? .general : .insertion
    }

    /// `UnstableSmallSortTypeImpl`, which also asks whether the type is `Copy` and how large.
    static func unstable(_ layout: SortLayout) -> SmallSort {
        if !layout.freeze { return .insertion }
        if layout.copy && layout.size <= 8 && layout.size * smallSortNetworkScratchLength <= maxStackArraySize {
            return .network
        }
        if layout.size * smallSortGeneralScratchLength <= maxStackArraySize { return .general }
        return .insertion
    }
}

/// Whether the unstable partition is the branchless Lomuto one, as for types up to 96 bytes.
func partitionsBranchless(_ layout: SortLayout) -> Swift.Bool {
    layout.size <= maxBranchlessPartitionSize
}
