// The `Mutex` namespace: exactly the functions and records generated code reaches through it.
export {
	lock,
	tryLock,
	readValueMutex as readValue,
	writeValueMutex as writeValue,
	release,
	newMutex as new,
	intoInner,
	getMut,
	getMutRef,
	DebugMutex as Debug,
} from "../sync.ts";
