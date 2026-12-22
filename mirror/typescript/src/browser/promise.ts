import type { Poll } from "../future/future.ts";
import { CloneWaker, type Context, dropWaker, wakeOwned, type Waker } from "../future/waker.ts";
import { panic } from "../lang/panic.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/result.ts";
import { isRust, raised } from "./boundary.ts";

/**
 * A future over the platform's promise: pending until it settles, then ready once. What it is
 * ready with is made when it is polled, since the conversions are the program's and run where
 * Rust polls the future, a panic among them too.
 */
export class PromiseFuture<T> {
	settled: (() => T) | null = null;
	waker: Context["waker"] | null = null;
	taken = false;
}

/** Settles `future` and wakes whoever polled it. */
function settle<T>(future: PromiseFuture<T>, settled: () => T): undefined {
	future.settled = settled;
	const waker = future.waker;
	future.waker = null;
	if (waker !== null) wakeOwned(waker);
}

/**
 * The future of a promise that may not reject: what it settles to, converted. A rejection is
 * not one the specification gives the operation, and is a panic where the future is polled.
 */
export function promise<P, T>(operation: () => PromiseLike<P>, convert: (value: P) => T): PromiseFuture<T> {
	const future = new PromiseFuture<T>();
	operation().then(
		(value) => settle(future, () => convert(value)),
		(thrown: unknown) =>
			settle(future, () => {
				if (isRust(thrown)) throw thrown;
				return raised(thrown);
			}),
	);
	return future;
}

/**
 * The future of a promise that may reject: `Ok` of what it settles to, or `Err` of what
 * `caught` makes of the rejection; one it makes nothing of is a panic. Without `caught`,
 * whatever the promise rejects with is the error.
 */
export function promiseResult<P, T, E>(operation: () => PromiseLike<P>, convert: (value: P) => T, caught?: (thrown: unknown) => E | undefined): PromiseFuture<Result<T, E | unknown>> {
	const future = new PromiseFuture<Result<T, E | unknown>>();
	operation().then(
		(value) => settle(future, () => ok(convert(value))),
		(thrown: unknown) =>
			settle(future, () => {
				if (isRust(thrown)) throw thrown;
				if (caught === undefined) return err(thrown);
				const error = caught(thrown);
				if (error === undefined) return raised(thrown);
				return err(error);
			}),
	);
	return future;
}

/** Whether an operation gave its promise: an engine that predates the promise gives nothing. */
function gave<P>(given: PromiseLike<P> | undefined | void): given is PromiseLike<P> {
	return given !== undefined;
}

/**
 * The future of a promise only some engines give: `make` makes it of what the operation gave,
 * where it gave one, and an engine that predates the promise gives `null`, `None` of it.
 */
export function optionalPromise<P, F>(operation: () => PromiseLike<P> | undefined | void, make: (given: () => PromiseLike<P>) => F): F | null {
	const given = operation();
	return gave(given) ? make(() => given) : null;
}

/** `Future::poll` of a promise's future. */
export function pollPromise<T>(future: PromiseFuture<T>, context: Context): Poll<T> {
	const settled = future.settled;
	if (settled === null) {
		const last = future.waker;
		future.waker = CloneWaker.clone(context.waker);
		if (last !== null) dropWaker(last);
		return { tag: "Pending" };
	}
	if (future.taken) return panic("a promise's future was polled after it was ready");
	future.taken = true;
	return { tag: "Ready", 0: settled() };
}
