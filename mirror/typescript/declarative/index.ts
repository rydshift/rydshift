// Primitives - Types and Namespaces
export type { Some, None, Ok, Err } from "./primitives.js";
export { Option, Result, ThisError } from "./primitives.js";

// Primitives - Individual Option functions
export {
	some,
	none,
	isSome,
	isNone,
	isSomeAnd,
	isNoneOr,
	optionExpect,
	optionUnwrap,
	optionUnwrapOr,
	optionUnwrapOrElse,
	optionUnwrapOrDefault,
	optionMap,
	optionMapOr,
	optionMapOrElse,
	optionInspect,
	okOr,
	okOrElse,
	optionAnd,
	andThen,
	optionOr,
	optionOrElse,
	optionFilter,
	optionXor,
	optionZip,
	optionZipWith,
	optionFlatten,
	optionTranspose,
	optionMatch,
	fromNullable,
	optionFromThrowable,
	optionFromThrowableAsync,
} from "./primitives.js";

// Primitives - Individual Result functions
export {
	ok,
	error,
	isOk,
	isErr,
	isOkAnd,
	isErrAnd,
	toOk,
	toErr,
	resultExpect,
	expectErr,
	resultUnwrap,
	unwrapErr,
	resultUnwrapOr,
	resultUnwrapOrElse,
	resultUnwrapOrDefault,
	resultMap,
	resultMapOr,
	resultMapOrElse,
	mapErr,
	resultInspect,
	inspectErr,
	resultAnd,
	resultAndThen,
	resultOr,
	resultOrElse,
	resultFlatten,
	resultTranspose,
	resultMatch,
	resultFromThrowable,
	resultFromThrowableAsync,
	fromPromise,
} from "./primitives.js";

// Primitives - Individual ThisError functions
export { createThisError, defineThisError, thisErrorToError } from "./primitives.js";

// Vec and Slice - Types and Namespaces
export { Vec, Slice } from "./vec.js";

// Vec - Individual functions
export {
	vecCreate,
	vecFrom,
	vecRange,
	vecRangeBigInt,
	vecPush,
	vecPop,
	vecGet,
	vecLen,
	vecIsEmpty,
	vecClear,
	vecInsert,
	vecRemove,
	vecFirst,
	vecLast,
	vecContains,
	vecToSlice,
	vecMap,
	vecFilter,
	vecFind,
	vecForEach,
	vecSome,
	vecEvery,
	vecReduce,
	vecSlice,
	vecConcat,
	vecReverse,
	vecSort,
	vecIter,
} from "./vec.js";

// Slice - Individual functions
export {
	sliceFrom,
	sliceGet,
	sliceLen,
	sliceIsEmpty,
	sliceFirst,
	sliceLast,
	sliceContains,
	sliceFind,
	sliceMap,
	sliceFilter,
	sliceForEach,
	sliceSome,
	sliceEvery,
	sliceReduce,
	subslice,
	sliceJoin,
	sliceToVec,
	sliceIter,
} from "./vec.js";

// Collections - Types and Namespaces
export { VecDeque, LinkedList, BinaryHeap } from "./collections.js";

// VecDeque - Individual functions
export {
	vecDequeCreate,
	vecDequePushBack,
	vecDequePushFront,
	vecDequePopBack,
	vecDequePopFront,
	vecDequeLen,
	vecDequeIsEmpty,
	vecDequeClear,
	vecDequeContains,
	vecDequeFront,
	vecDequeBack,
	vecDequeGet,
	vecDequeFind,
	vecDequeMap,
	vecDequeFilter,
	vecDequeForEach,
	vecDequeIter,
} from "./collections.js";

// LinkedList - Individual functions
export {
	linkedListCreate,
	linkedListPushBack,
	linkedListPushFront,
	linkedListPopBack,
	linkedListPopFront,
	linkedListLen,
	linkedListIsEmpty,
	linkedListClear,
	linkedListContains,
	linkedListFront,
	linkedListBack,
	linkedListFind,
	linkedListMap,
	linkedListFilter,
	linkedListForEach,
	linkedListIter,
} from "./collections.js";

// BinaryHeap - Individual functions
export {
	binaryHeapCreate,
	binaryHeapPush,
	binaryHeapPop,
	binaryHeapPeek,
	binaryHeapLen,
	binaryHeapIsEmpty,
	binaryHeapClear,
	binaryHeapIter,
} from "./collections.js";

// Maps and Sets - Types and Namespaces
export { HashMap, HashSet, BTreeMap, BTreeSet } from "./maps.js";

// HashMap - Individual functions
export {
	hashMapCreate,
	hashMapInsert,
	hashMapGet,
	hashMapGetUnchecked,
	hashMapRemove,
	hashMapContainsKey,
	hashMapLen,
	hashMapIsEmpty,
	hashMapClear,
	hashMapKeys,
	hashMapValues,
	hashMapIter,
	hashMapForEach,
	hashMapMap,
	hashMapFilter,
} from "./maps.js";

// HashSet - Individual functions
export {
	hashSetCreate,
	hashSetInsert,
	hashSetContains,
	hashSetRemove,
	hashSetLen,
	hashSetIsEmpty,
	hashSetClear,
	hashSetIter,
	hashSetForEach,
	hashSetFilter,
	hashSetUnion,
	hashSetIntersection,
	hashSetDifference,
} from "./maps.js";

// BTreeMap - Individual functions
export {
	btreeMapCreate,
	btreeMapInsert,
	btreeMapGet,
	btreeMapGetUnchecked,
	btreeMapRemove,
	btreeMapContainsKey,
	btreeMapLen,
	btreeMapIsEmpty,
	btreeMapClear,
	btreeMapKeys,
	btreeMapValues,
	btreeMapIter,
	btreeMapForEach,
	btreeMapMap,
	btreeMapFilter,
} from "./maps.js";

// BTreeSet - Individual functions
export {
	btreeSetCreate,
	btreeSetInsert,
	btreeSetContains,
	btreeSetRemove,
	btreeSetLen,
	btreeSetIsEmpty,
	btreeSetClear,
	btreeSetIter,
	btreeSetForEach,
	btreeSetFilter,
	btreeSetUnion,
	btreeSetIntersection,
	btreeSetDifference,
} from "./maps.js";

// Synchronization - Types and Namespaces
export { Mutex, AsyncMutex, RwLock, Cell, RefCell } from "./sync.js";

// Mutex - Individual functions
export { mutexCreate, mutexLock, mutexSet, mutexUpdate } from "./sync.js";

// AsyncMutex - Individual functions
export { asyncMutexCreate, asyncMutexLock, asyncMutexIsLocked } from "./sync.js";

// RwLock - Individual functions
export {
	rwLockCreate,
	rwLockRead,
	rwLockReleaseRead,
	rwLockWrite,
	rwLockReleaseWrite,
	rwLockGet,
} from "./sync.js";

// Cell - Individual functions
export { cellCreate, cellGet, cellSet, cellReplace, cellUpdate } from "./sync.js";

// RefCell - Individual functions
export {
	refCellCreate,
	refCellBorrow,
	refCellBorrowMut,
	refCellRelease,
	refCellReleaseMut,
	refCellGet,
} from "./sync.js";
