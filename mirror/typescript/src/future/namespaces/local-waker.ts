// The `LocalWaker` namespace: exactly the records generated code reaches through it. Its functions
// are the waker's, as a local waker is a waker's `RawWaker`.
export {
	dropWaker as drop,
	CloneWaker as Clone,
	DebugLocalWaker as Debug,
} from "../waker.ts";
