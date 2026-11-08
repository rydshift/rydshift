// The `Mutex` namespace: exactly the functions and records generated code reaches through it.
export {
	lock,
	tryLock,
	isPoisoned,
	clearPoison,
	readValueMutex as readValue,
	newMutex as new,
	intoInner,
	getMut,
	getMutRef,
	DebugMutex as Debug,
} from "../sync.ts";
