/// The group of control bytes a table reads, as a type: what a witness that makes a table is
/// handed in place of the value a call is.
public protocol TableGroupKind {
    static var group: TableGroup { get }
}

/// The layout of a table's items, as a type, where the code that made it was handed one: how many
/// buckets a small table starts with follows from whether its items are at most one byte, at most
/// three, or more. Generic code composes the layout of an entry of its parts' (`rust`), which is
/// missing where any part's is.
public protocol TableItemsKind {
    static var rust: RustLayout? { get }
}

extension TableItemsKind {
    /// The size of an item, as far as hashbrown reads it.
    public static var itemSize: Swift.Int? { rust?.size }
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

/// The layouts of items a table is handed.
public enum TableItems {
    /// Items of a layout nothing hands the code that made the table, which grow as items of four
    /// bytes or more do.
    public enum Missing: TableItemsKind {
        public static var rust: RustLayout? { nil }
    }

    /// Items of the layout generic code is handed.
    public enum Of<Layout: SortLayoutKind>: TableItemsKind {
        public static var rust: RustLayout? { Layout.rust }
    }
}
