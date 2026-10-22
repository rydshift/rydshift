// Waiting on the thread the island runs on, which a page's main thread may not do.

/** Whether the thread this runs on may wait: a page's main thread may not. */
export function canBlock(): boolean {
	if (typeof SharedArrayBuffer === "undefined") return false;
	try {
		Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 1, 0);
		return true;
	} catch (error) {
		if (error instanceof TypeError) return false;
		throw error;
	}
}

/** Why an island on a thread that may not wait cannot go on. */
export const CANNOT_BLOCK =
	"an island on a thread that may not wait, a page's main thread, cannot start a thread, sleep or wait for one: a program whose island runs threads runs in a worker";

/**
 * Waits `milliseconds` on this thread, which may wait. Nothing wakes the wait, so it ends
 * when the time does.
 */
export function block(milliseconds: number): undefined {
	const waited = new Int32Array(new SharedArrayBuffer(4));
	const until = performance.now() + milliseconds;
	for (let left = milliseconds; left > 0; left = until - performance.now()) {
		Atomics.wait(waited, 0, 0, left);
	}
}
