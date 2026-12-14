import type { Poll } from "../future/future.ts";
import { Context, Waker } from "../future/waker.ts";
import { entry } from "./boundary.ts";

/** A scope the program runs in: a window, or a worker's global. */
type Scope = { queueMicrotask(callback: () => void): void };

/** What polls a future of Rust's: its `Future` record. */
type FutureRecord<F> = { poll(future: F, context: Context): Poll<undefined> };

/** A future the executor runs to its end. */
type Task<F> = {
	readonly scope: Scope;
	readonly future: F;
	readonly record: FutureRecord<F>;
	readonly drop: ((future: F) => void) | undefined;
	scheduled: boolean;
	done: boolean;
};

/**
 * `spawn_local`: runs `future` on the platform's event loop. It is polled on a microtask, and
 * again whenever its waker is woken, until it is ready; then it is dropped. Each poll is an
 * entry into the program.
 */
export function spawnLocal<F>(scope: Scope, future: F, record: FutureRecord<F>, drop?: (future: F) => void): undefined {
	const task: Task<F> = { scope, future, record, drop, scheduled: false, done: false };
	schedule(task);
}

function schedule<F>(task: Task<F>): undefined {
	if (task.scheduled || task.done) return;
	task.scheduled = true;
	task.scope.queueMicrotask(() => run(task));
}

function run<F>(task: Task<F>): undefined {
	task.scheduled = false;
	if (task.done) return;
	const context = new Context(new Waker(() => schedule(task)));
	entry(() => {
		const polled = task.record.poll(task.future, context);
		if (polled.tag === "Ready") {
			task.done = true;
			task.drop?.(task.future);
		}
	});
}
