/// `cell::BorrowError`: what `RefCell::try_borrow` gives while the cell is borrowed mutably.
public struct BorrowError: Sendable {
    public init() {}

    /// Derived: the struct's name.
    public enum Debug: DebugWitness {
        public typealias Value = BorrowError

        public static func fmt(_ value: BorrowError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("BorrowError"))
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = BorrowError

        public static func fmt(_ value: BorrowError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Str("RefCell already mutably borrowed"))
        }
    }
}

/// `cell::BorrowMutError`: what `RefCell::try_borrow_mut` gives while the cell is borrowed.
public struct BorrowMutError: Sendable {
    public init() {}

    /// Derived: the struct's name.
    public enum Debug: DebugWitness {
        public typealias Value = BorrowMutError

        public static func fmt(_ value: BorrowMutError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("BorrowMutError"))
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = BorrowMutError

        public static func fmt(_ value: BorrowMutError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Str("RefCell already borrowed"))
        }
    }
}
