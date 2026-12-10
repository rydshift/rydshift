export {
	newAtomic as new, newAtomicBool as newBool, newAtomicPtr as newPtr, load, store, swap, compareExchange, compareExchangeWeak,
	fetchAdd, fetchSub, fetchAnd, fetchNand, fetchOr, fetchXor, fetchMax, fetchMin,
	fetchNot, fetchUpdate, update, tryUpdate, getMut, intoInner,
	DebugAtomic as Debug, DefaultAtomic as Default, DefaultAtomicBool as DefaultBool, DefaultAtomicPtr as DefaultPtr,
} from "../atomic.ts";
