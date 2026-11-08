// The `Io` namespace: exactly the functions and records generated code reaches through it.
export {
	print,
	eprint,
	writeFmt,
	writeBytes,
	writeCount,
	flush,
	exit,
	abort,
} from "../io.ts";
export {
	Debug, Display, Error, ErrorKindDebug, ErrorKindDisplay, fromKind, getRef, intoInner, kind, newError, other, source,
} from "../error.ts";
export { defaultWriteAll, defaultWriteFmt, SliceWrite, StderrWrite, StdoutWrite, VecDequeWrite, VecWrite, wideWrites } from "../write.ts";
export type { IoWriteRecord } from "../write.ts";
