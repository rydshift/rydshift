// The `TokenStream` namespace: the empty stream's functions and records.
export {
	expandExpr,
	extendItems,
	extendStreams,
	extendTrees,
	fromStreams,
	fromTrees,
	intoIter,
	isEmpty,
	newStream as new,
} from "../proc-macro.ts";
export {
	CloneTokenStream as Clone,
	DebugTokenStream as Debug,
	DefaultTokenStream as Default,
	DisplayTokenStream as Display,
	FromStrBridged as FromStr,
} from "../records.ts";
