// The `Future` namespace: the functions and records generated code reaches through it, and
// `drive`, which a host runs a returned future with.
export {
	caller,
	drive,
	drop,
	fromCoroutine,
	poll,
	ready,
	FutureFuture as Future,
} from "../future.ts";
export { promise, promisedFuture } from "../promise.ts";
