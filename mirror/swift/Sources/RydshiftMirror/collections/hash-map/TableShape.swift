/// The group of control bytes a table reads, as a type: what a witness that makes a table is
/// handed in place of the value a call is.
public protocol TableGroupKind {
    static var group: TableGroup { get }
}

/// The size of a table's items, as a type, as far as hashbrown reads it: how many buckets a small
/// table starts with follows from whether its items are at most one byte, at most three, or more.
public protocol TableItemsKind {
    static var itemSize: Swift.Int? { get }
}

extension TableGroup {
    public enum Wide: TableGroupKind {
        public static var group: TableGroup { .wide }
    }

    public enum Neon: TableGroupKind {
        public static var group: TableGroup { .neon }
    }

    public enum Generic: TableGroupKind {
        public static var group: TableGroup { .generic }
    }

    public enum GenericNarrow: TableGroupKind {
        public static var group: TableGroup { .genericNarrow }
    }
}

/// The sizes of items a table tells apart.
public enum TableItems {
    /// Items of no more than one byte.
    public enum UpToOne: TableItemsKind {
        public static var itemSize: Swift.Int? { 1 }
    }

    /// Items of two or three bytes.
    public enum UpToThree: TableItemsKind {
        public static var itemSize: Swift.Int? { 3 }
    }

    /// Items of four bytes or more, or of a size nothing can tell, which grow alike.
    public enum Wider: TableItemsKind {
        public static var itemSize: Swift.Int? { nil }
    }

    /// Items of the layout generic code is handed.
    public enum Of<Layout: SortLayoutKind>: TableItemsKind {
        public static var itemSize: Swift.Int? { Layout.layout.size }
    }
}
