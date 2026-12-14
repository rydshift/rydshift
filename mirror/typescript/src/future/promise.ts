// A future of Rust's as a promise of JavaScript's, for a function a JavaScript caller awaits:
// the runtime polls it on the event loop, again whenever its waker is woken, until it is ready.

import { type Future, stepFuture } from "./future.ts";
import { Context, Waker } from "./waker.ts";

/**
 * A promise of what `future` gives. It is first polled on a microtask, and again on one each
 * time its waker is woken. A panic that ends it rejects the promise with the panic, as a call
 * that panics throws it to its caller.
 */
export function promise<T>(future: Future<T>): Promise<T> {
	let release!: () => void;
	const made = new Promise<T>((resolve, reject) => {
		let scheduled = false;
		let done = false;
		release = () => {
			done = true;
		};
		const waker = new Waker(() => schedule());
		const run = (): undefined => {
			scheduled = false;
			if (done) return;
			try {
				const polled = stepFuture(future, new Context(waker));
				if (polled.tag === "Ready") {
					done = true;
					resolve(polled[0]);
				}
			} catch (error) {
				done = true;
				reject(error);
			}
		};
		const schedule = (): undefined => {
			if (scheduled || done) return;
			scheduled = true;
			Promise.resolve().then(run, reject);
		};
		schedule();
	});
	promised.set(made, { future, release });
	return made;
}

/** The future each promise `promise` made polls, and what stops it polling that future. */
const promised = new WeakMap<Promise<unknown>, { readonly future: Future<unknown>; readonly release: () => void }>();

/**
 * The future `value` polls, where it is a promise `promise` made, taken back from it so that its caller polls it
 * itself, as a program that blocks on it does: the promise polls it no more. Null of anything else.
 */
export function promisedFuture(value: unknown): Future<unknown> | null {
	if (!(value instanceof Promise)) return null;
	const held = promised.get(value);
	if (held === undefined) return null;
	promised.delete(value);
	held.release();
	return held.future;
}
