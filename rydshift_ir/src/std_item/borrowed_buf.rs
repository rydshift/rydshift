//! A buffer filled from its start, `BorrowedBuf`, and what writes the part of it not yet filled,
//! `BorrowedCursor`: how much each holds and has filled, whether the rest is initialized, and
//! what is appended to it or read into it.

parsed_items! {
    /// A method of `BorrowedBuf` or `BorrowedCursor`.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum BorrowedBufFunction {
        Capacity = "core::io::borrowed_buf::BorrowedBuf::capacity",
        Len = "core::io::borrowed_buf::BorrowedBuf::len",
        IsInit = "core::io::borrowed_buf::BorrowedBuf::is_init",
        Filled = "core::io::borrowed_buf::BorrowedBuf::filled",
        FilledMut = "core::io::borrowed_buf::BorrowedBuf::filled_mut",
        IntoFilled = "core::io::borrowed_buf::BorrowedBuf::into_filled",
        IntoFilledMut = "core::io::borrowed_buf::BorrowedBuf::into_filled_mut",
        Unfilled = "core::io::borrowed_buf::BorrowedBuf::unfilled",
        Clear = "core::io::borrowed_buf::BorrowedBuf::clear",
        SetInit = "core::io::borrowed_buf::BorrowedBuf::set_init",
        CursorReborrow = "core::io::borrowed_buf::BorrowedCursor::reborrow",
        CursorCapacity = "core::io::borrowed_buf::BorrowedCursor::capacity",
        CursorWritten = "core::io::borrowed_buf::BorrowedCursor::written",
        CursorIsInit = "core::io::borrowed_buf::BorrowedCursor::is_init",
        CursorSetInit = "core::io::borrowed_buf::BorrowedCursor::set_init",
        CursorAsMut = "core::io::borrowed_buf::BorrowedCursor::as_mut",
        CursorAdvanceChecked = "core::io::borrowed_buf::BorrowedCursor::advance_checked",
        CursorAdvance = "core::io::borrowed_buf::BorrowedCursor::advance",
        CursorAppend = "core::io::borrowed_buf::BorrowedCursor::append",
        CursorWithUnfilledBuf = "core::io::borrowed_buf::BorrowedCursor::with_unfilled_buf",
        CursorEnsureInit = "core::io::borrowed_buf::BorrowedCursor::ensure_init",
    }
}
