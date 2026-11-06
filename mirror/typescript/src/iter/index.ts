import type { Iter as IterClass } from "./iter.ts";

export * as Iter from "./namespaces/iter.ts";
export * as IterDebug from "./namespaces/iter-debug.ts";
export type Iter<T> = IterClass<T>;

export { Peekable } from "./iter.ts";
export type {
	DoubleEndedIter,
	ArrayIter,
	UncountedIter,
	TextIter,
	SpliceIter,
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
