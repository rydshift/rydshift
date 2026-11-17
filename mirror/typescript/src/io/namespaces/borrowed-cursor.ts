// The `BorrowedCursor` namespace: exactly the functions and records generated code reaches through it.
export {
	cursorAdvance as advance,
	cursorAdvanceChecked as advanceChecked,
	cursorAppend as append,
	cursorAsMut as asMut,
	cursorCapacity as capacity,
	cursorEnsureInit as ensureInit,
	cursorIsInit as isInit,
	cursorReborrow as reborrow,
	cursorSetInit as setInit,
	cursorWithUnfilledBuf as withUnfilledBuf,
	cursorWritten as written,
	DebugBorrowedCursor as Debug,
} from "../borrowed-buf.ts";
