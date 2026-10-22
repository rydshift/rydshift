// A future of Rust's as a promise of JavaScript's, for a function a JavaScript caller awaits:
// the runtime polls it on the event loop, again whenever its waker is woken, until it is ready.

import { Context, type Future, Waker, stepFuture } from "./future.ts";

/**
 * A promise of what `future` gives. It is first polled on a microtask, and again on one each
 * time its waker is woken. A panic that ends it rejects the promise with the panic, as a call
 * that panics throws it to its caller.
 */
export function promise<T>(future: Future<T>): Promise<T> {
	return new Promise<T>((resolve, reject) => {
		let scheduled = false;
		let done = false;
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
}
