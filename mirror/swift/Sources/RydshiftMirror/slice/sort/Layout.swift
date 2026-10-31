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
public protocol SortLayoutKind {
    static var layout: SortLayout { get }
}

/// The layout of a type generic code is handed, as a type: what its sorts read, and the type's
/// name, which `PhantomData`'s `Debug` writes.
public protocol TypeLayoutKind: SortLayoutKind, TypeName {}

/// A size in bytes as a type, its bits written from the highest.
public protocol SortSizeKind {
    static var size: Swift.Int { get }
}

/// Whether a type is `Copy`, or `Freeze`, as a type.
public protocol SortFlagKind {
    static var isSet: Swift.Bool { get }
}

extension SortLayout {
    public enum Of<Size: SortSizeKind, Copying: SortFlagKind, Freezing: SortFlagKind>: SortLayoutKind {
        public static var layout: SortLayout {
            SortLayout(size: Size.size, copy: Copying.isSet, freeze: Freezing.isSet)
        }
    }

    /// The layout `Laid` gives of the type `Naming` names.
    public enum Named<Laid: SortLayoutKind, Naming: TypeName>: TypeLayoutKind {
        public static var layout: SortLayout { Laid.layout }

        public static func name() -> Str { Naming.name() }
    }

    public enum Zero: SortSizeKind {
        public static var size: Swift.Int { 0 }
    }

    /// The size `Half` is followed by a zero bit.
    public enum Twice<Half: SortSizeKind>: SortSizeKind {
        public static var size: Swift.Int { Half.size * 2 }
    }

    /// The size `Half` is followed by a one bit.
    public enum TwicePlusOne<Half: SortSizeKind>: SortSizeKind {
        public static var size: Swift.Int { Half.size * 2 + 1 }
    }

    public enum Yes: SortFlagKind {
        public static var isSet: Swift.Bool { true }
    }

    public enum No: SortFlagKind {
        public static var isSet: Swift.Bool { false }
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
