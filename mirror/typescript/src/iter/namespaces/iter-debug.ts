// The `IterDebug` namespace: the `Debug` record of each standard iterator, which generated code
// makes of the records of what the iterator holds.
export {
	adaptiveZip,
	arrayIntoIter,
	bytes,
	chain,
	charIndices,
	chars,
	cloned,
	copied,
	cycle,
	crossed,
	empty,
	enumerate,
	filter,
	filterMap,
	flatMap,
	flatten,
	fromFn,
	fuse,
	inspect,
	map,
	mapWhile,
	once,
	opaqueZip,
	optionIntoIter,
	optionIter,
	optionIterMut,
	peekable,
	program,
	repeat,
	repeatN,
	rev,
	scan,
	skip,
	skipWhile,
	sliceIter,
	sliceIterMut,
	stepBy,
	successors,
	take,
	takeWhile,
	vecIntoIter,
	zip,
} from "../debug.ts";
export { ioBytes, ioLines, ioSplit } from "../../io/records.ts";
export { debugSlicePieces as slicePieces } from "../../vec/pieces.ts";
export { debugMutWindows as mutWindows, debugSliceWindows as sliceWindows } from "../../vec/windows.ts";
export {
	dequeDrain,
	entries,
	entriesMut,
	halfListed,
	hashDrainEntries,
	hashDrainListed,
	hashSetOperation,
	heapDrain,
	listed,
	listedMut,
	resultIntoIter,
	resultIter,
	resultIterMut,
	setIntoIter,
	setRange,
	stringDrain,
	vecDrain,
} from "../../collections/iterator-debug.ts";
export {
	difference as btreeSetDifference,
	intersection as btreeSetIntersection,
	symmetricDifference as btreeSetSymmetricDifference,
	union as btreeSetUnion,
} from "../../collections/btree-set/debug.ts";
export { debugDequeIter as dequeIter, debugDequeIterMut as dequeIterMut } from "../../collections/vec-deque/iter.ts";
export { debugListIter as listIter, debugListIterMut as listIterMut } from "../../collections/linked-list/records.ts";
export { DebugEscapeDebug as charEscapeDebug } from "../../char/char.ts";
export { debugStrPieces as strPieces } from "../../str/pieces.ts";
export { debugPlacedPieces as placedPieces } from "../../str/placed-pieces.ts";
export {
	DebugCharEscapeDefault as charEscapeDefault,
	DebugCharEscapeUnicode as charEscapeUnicode,
	DebugStrEscapeDebug as strEscapeDebug,
	DebugTextEscapeDefault as strEscapeDefault,
	DebugTextEscapeUnicode as strEscapeUnicode,
} from "../../char/escapes.ts";
export { debugOnceWith as onceWith, debugRepeatWith as repeatWith } from "../with.ts";
export { DebugEncodeUtf16 as encodeUtf16, debugDecodeUtf16 as decodeUtf16 } from "../../str/utf16.ts";
export { DebugUtf8Chunks as utf8Chunks } from "../../str/lossy.ts";
export { DebugCStrBytes as cStrBytes, DebugCStrBytesUnsigned as cStrBytesUnsigned } from "../../ffi/bytes.ts";
export { DebugAsciiEscape as asciiEscapeDefault, DebugEscapeAscii as escapeAscii } from "../../vec/ascii.ts";
export { debugChunkBy as chunkBy } from "../../vec/chunk-by.ts";
export { debugExtractIf as extractIf } from "../../vec/extract-if.ts";
export { debugListExtractIf as listExtractIf } from "../../collections/linked-list/extract-if.ts";
export { debugHashExtractIf as hashExtractIf } from "../../collections/hash-map/extract-if.ts";
export {
	debugBTreeMapExtractIf as btreeMapExtractIf,
	debugBTreeSetExtractIf as btreeSetExtractIf,
} from "../../collections/btree-map/extract-if.ts";
