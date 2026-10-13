// The `RwLock` namespace: exactly the functions and records generated code reaches through it.
export {
	read,
	write,
	readValueRwLock as readValue,
	writeValueRwLock as writeValue,
	releaseRead,
	releaseWrite,
	newRwLock as new,
	DebugRwLock as Debug,
} from "../sync.ts";
