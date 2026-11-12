// The `OnceLock` namespace, a `OnceCell` of any thread.
export {
	newOnceLock as new,
	fromOnceLock as from,
	get,
	getMut,
	getMutRef,
	set,
	getOrInit,
	getOrInit as getMutOrInit,
	getMutOrInitRef,
	take,
	intoInner,
	dropOnce as drop,
	PartialEqOnce as PartialEq,
	CloneOnce as Clone,
	DefaultOnceLock as Default,
	DebugOnce as Debug,
} from "../once.ts";
