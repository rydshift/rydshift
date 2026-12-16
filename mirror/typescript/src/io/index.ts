export * as Io from "./namespaces/io.ts";

export { ProcessExit } from "./io.ts";
export { eprint, print } from "./streams.ts";
export { errorsOfDarwin, errorsOfLinux, IoError } from "./error.ts";
export type { ErrorKind } from "./error.ts";
export type { IoWriteRecord } from "./write.ts";
import type { Chain as ChainObject, Take as TakeObject } from "./read/adapters.ts";
import type { SeekFrom as SeekFromObject } from "./read/defaults.ts";
import type {
	Cursor as CursorObject,
	Empty as EmptyObject,
	Repeat as RepeatObject,
	Sink as SinkObject,
} from "./read/readers.ts";
export type { BufReadRecord, IoReadRecord, ReadCursor, SeekRecord } from "./read/defaults.ts";
export * as Cursor from "./namespaces/cursor.ts";
export type CursorType<T> = CursorObject<T>;
export * as SeekFrom from "./namespaces/seek-from.ts";
export type SeekFromType<Position = bigint> = SeekFromObject<Position>;
export * as IoEmpty from "./namespaces/io-empty.ts";
export type IoEmptyType = EmptyObject;
export * as IoSink from "./namespaces/io-sink.ts";
export type IoSinkType = SinkObject;
export * as IoRepeat from "./namespaces/io-repeat.ts";
export type IoRepeatType = RepeatObject;
export * as IoTake from "./namespaces/io-take.ts";
export type IoTakeType<T> = TakeObject<T>;
export * as IoChain from "./namespaces/io-chain.ts";
export type IoChainType<T, U> = ChainObject<T, U>;
import type { BufReader as BufReaderObject } from "./buffered/reader.ts";
import type {
	BufWriter as BufWriterObject,
	IntoInnerError as IntoInnerErrorObject,
	WriterPanicked as WriterPanickedObject,
} from "./buffered/writer.ts";
import type { LineWriter as LineWriterObject } from "./buffered/line-writer.ts";
export * as BufReader from "./namespaces/buf-reader.ts";
export type BufReaderType<R> = BufReaderObject<R>;
export * as BufWriter from "./namespaces/buf-writer.ts";
export type BufWriterType<W> = BufWriterObject<W>;
export * as LineWriter from "./namespaces/line-writer.ts";
export type LineWriterType<W> = LineWriterObject<W>;
import type { BorrowedBuf as BorrowedBufObject, BorrowedCursor as BorrowedCursorObject } from "./borrowed-buf.ts";
export * as BorrowedBuf from "./namespaces/borrowed-buf.ts";
export type BorrowedBufType<T> = BorrowedBufObject<T>;
export * as BorrowedCursor from "./namespaces/borrowed-cursor.ts";
export type BorrowedCursorType<T> = BorrowedCursorObject<T>;
export * as IntoInnerError from "./namespaces/into-inner-error.ts";
export type IntoInnerErrorType<W> = IntoInnerErrorObject<W>;
export * as WriterPanicked from "./namespaces/writer-panicked.ts";
export * as Stdin from "./namespaces/stdin.ts";
export * as StdinLock from "./namespaces/stdin-lock.ts";
export type WriterPanickedType = WriterPanickedObject;
