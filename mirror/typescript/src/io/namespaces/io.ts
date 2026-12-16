// The `Io` namespace: exactly the functions and records generated code reaches through it.
export { abort, exit } from "../io.ts";
export { readBuf, readBufExact } from "../borrowed-buf.ts";
export {
	DebugStderr, DebugStderrLock, DebugStdout, DebugStdoutLock, eprint, print, StderrWrite, StdoutWrite,
} from "../streams.ts";
export {
	Debug, Display, dropError, Error, ErrorKindClone, ErrorKindDebug, ErrorKindDisplay, ErrorKindHash, ErrorKindOrd, ErrorKindPartialEq, ErrorKindPartialOrd, fromKind,
	cause, fromRawOsError, getMut, getRef, intoInner, kind, lastOsError, newError, other, rawOsError, source,
} from "../error.ts";
export {
	CursorSliceWrite, CursorVecWrite, defaultWriteAll, defaultWriteFmt, SinkWrite, SliceWrite, VecDequeWrite, VecWrite,
} from "../write.ts";
export {
	exactBufReads, exactReads, exactSeeks, exactWrites, heldPosition, heldSeeks, numberBufReads, numberCount, numberReads,
	numberWrites, wideBufReads, wideCount, wideReads, wideWrites,
} from "../held.ts";
export {
	defaultReadBuf, defaultReadExact, defaultReadLine, defaultReadToEnd, defaultReadToString, defaultReadUntil,
	defaultRewind, defaultSeekRelative, defaultSkipUntil, defaultStreamPosition, PLAIN_TEXT, readDefaults, TEXT_OBJECTS,
} from "../read/defaults.ts";
export type { BufReadRecord, IoReadRecord, ReadCursor, SeekFrom, SeekRecord, TextBuffer } from "../read/defaults.ts";
export {
	DequeBufRead, DequeRead, cursorBufRead, cursorNew, cursorRead, cursorSeek, Empty, EmptyBufRead, EmptyRead, EmptySeek, empty,
	getMutRef as cursorGetMutRef, getRef as cursorGetRef, intoInner as cursorIntoInner, position as cursorPosition,
	Repeat, RepeatRead, repeat, setPosition as cursorSetPosition, Sink, sink, SliceBufRead, SliceRead,
} from "../read/readers.ts";
export {
	Chain, chain, chainBufRead, heldReach, placedReach, chainGetMut, chainGetRef, chainRead, Take, take, takeBufRead,
	takeGetMutRef, takeGetRef, takeLimit, takePosition, takeRead, takeSeek, takeSetLimit,
} from "../read/adapters.ts";
export { Bytes, bytes, Lines, lines, readToString, Split, split } from "../read/iterators.ts";
export {
	BUF_WRITER_COPY, copy, copyDeque, copyFromBufReader, copySlice, copyToBufWriter, copyToVec, UNBUFFERED_COPY, VEC_COPY,
} from "../read/copy.ts";
export {
	advance as ioSliceAdvance, advanceMut as ioSliceMutAdvance, advanceSlices as ioSlicesAdvance,
	advanceSlicesMut as ioSlicesMutAdvance, defaultReadVectored, defaultWriteAllVectored, defaultWriteVectored,
} from "../vectored.ts";
export { DebugStdin, DebugStdinLock, StdinBufRead, StdinRead, stdinLines, stdinReadLine } from "../stdin.ts";
export { bufReaderHint, chainHint, emptyHint, placeHint, repeatHint, sliceHint, takeHint } from "../read/hints.ts";
export type { IoWriteRecord } from "../write.ts";
