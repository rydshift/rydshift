// The `RefRecord` namespace: exactly the functions and records generated code reaches through it.
export {
	defaultStr,
	fmt,
	partialEq,
	partialOrd,
	ord,
	hash,
	asRef,
	borrow,
	asFd,
	cloneShared,
	sharedPartialEq,
	sharedPartialOrd,
	placedPartialEq,
	placedPartialOrd,
} from "../ref-record.ts";
export { bufRead, bufReadAlone, fmtWrite, ioRead, ioWrite, seek } from "../../io/places.ts";
export { future, pinnedFuture } from "../../future/places.ts";
export { borrowedHasher } from "../../hash/forwarding.ts";
