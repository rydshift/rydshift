import { Context, type Poll } from "../future/future.ts";
import { panic } from "../lang/panic.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/index.ts";
import { isRust, raised } from "./boundary.ts";

/** A future over the platform's promise: pending until it settles, then ready once. */
export class PromiseFuture<T> {
	settled: { readonly value: T } | { readonly thrown: unknown } | null = null;
	waker: Context["waker"] | null = null;
	taken = false;
}

/** Settles `future` and wakes whoever polled it. */
function settle<T>(future: PromiseFuture<T>, settled: { readonly value: T } | { readonly thrown: unknown }): undefined {
	future.settled = settled;
	const waker = future.waker;
	future.waker = null;
	waker?.wakeup?.();
}

/** Converts what a promise settles to, holding a panic the conversion raises for the poll. */
function settling<T>(future: PromiseFuture<T>, convert: () => T): undefined {
	try {
		settle(future, { value: convert() });
	} catch (thrown) {
		settle(future, { thrown });
	}
}

/**
 * The future of a promise that may not reject: what it settles to, converted. A rejection is
 * not one the specification gives the operation, and is a panic where the future is polled.
 */
export function promise<P, T>(operation: () => PromiseLike<P>, convert: (value: P) => T): PromiseFuture<T> {
	const future = new PromiseFuture<T>();
	operation().then(
		(value) => settling(future, () => convert(value)),
		(thrown: unknown) => settle(future, { thrown: isRust(thrown) ? thrown : raised(thrown) }),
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
		(value) => settling(future, () => ok(convert(value))),
		(thrown: unknown) =>
			settling(future, () => {
				if (isRust(thrown)) throw thrown;
				if (caught === undefined) return err(thrown);
				const error = caught(thrown);
				if (error === undefined) throw raised(thrown);
				return err(error);
			}),
	);
	return future;
}

/** Whether an operation gave its promise: an engine that predates the promise gives nothing. */
function gave<P>(given: PromiseLike<P> | void): given is PromiseLike<P> {
	return given !== undefined;
}

/**
 * The future of a promise only some engines give: `make` makes it of what the operation gave,
 * where it gave one, and an engine that predates the promise gives `null`, `None` of it.
 */
export function optionalPromise<P, F>(operation: () => PromiseLike<P> | void, make: (given: () => PromiseLike<P>) => F): F | null {
	const given = operation();
	return gave(given) ? make(() => given) : null;
}

/** `Future::poll` of a promise's future. */
export function pollPromise<T>(future: PromiseFuture<T>, context: Context): Poll<T> {
	const settled = future.settled;
	if (settled === null) {
		future.waker = context.waker;
		return { tag: "Pending" };
	}
	if (future.taken) return panic("a promise's future was polled after it was ready");
	future.taken = true;
	if ("thrown" in settled) throw settled.thrown;
	return { tag: "Ready", 0: settled.value };
}
