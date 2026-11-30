import type { Iter as IterClass } from "./iter.ts";

export * as Iter from "./namespaces/iter.ts";
export * as IterDebug from "./namespaces/iter-debug.ts";
export type IterType<T> = IterClass<T>;

export { Peekable, branched, proceed, stop } from "./iter.ts";
export type { OnceWith, RepeatWith } from "./with.ts";
export type {
	ControlFlow,
	DoubleEndedIter,
	ErasedIteratorRecord,
	IteratorRecord,
	ArrayIter,
	UncountedIter,
	TextIter,
	SpliceIter,
	BoxedIter,
	ByRefIter,
	RecordIter,
	FromFnIter,
	RepeatIter,
	RepeatNIter,
	SuccessorsIter,
	MapIter,
	FilterIter,
	FilterMapIter,
	EnumerateIter,
	ZipIter,
	ChainIter,
	TakeIter,
	SkipIter,
	TakeWhileIter,
	SkipWhileIter,
	MapWhileIter,
	StepByIter,
	RevIter,
	FlatMapIter,
	FlattenIter,
	ScanIter,
	InspectIter,
	FuseIter,
	CycleIter,
} from "./iter.ts";
