// The `RwLock` namespace: exactly the functions and records generated code reaches through it.
export {
	read,
	write,
	tryRead,
	tryWrite,
	isPoisonedRwLock as isPoisoned,
	clearPoisonRwLock as clearPoison,
	intoInnerRwLock as intoInner,
	getMutRwLock as getMut,
	getMutRefRwLock as getMutRef,
	readValueRwLock as readValue,
	newRwLock as new,
	DebugRwLock as Debug,
} from "../sync.ts";
