import { describe, expect, it } from "vitest";
import { drive, fromCoroutine } from "../src/future/future.ts";
import { type Context, wake } from "../src/future/waker.ts";
import { promise, promisedFuture } from "../src/future/promise.ts";
import { RustPanic, panic } from "../src/lang/panic.ts";

describe("a future as the promise a JavaScript caller awaits", () => {
	it("is polled on a microtask, again each time it is woken, until it is ready", async () => {
		const polls: string[] = [];
		let pending = 2;
		const future = fromCoroutine(function* (context: Context) {
			let current = context;
			while (pending > 0) {
				polls.push(`pending ${pending}`);
				pending -= 1;
				wake(current.waker);
				current = yield undefined;
			}
			polls.push("ready");
			return 42;
		});
		const settled = promise(future);
		// Nothing is polled until the caller's synchronous code has run.
		expect(polls).toEqual([]);
		await expect(settled).resolves.toBe(42);
		expect(polls).toEqual(["pending 2", "pending 1", "ready"]);
	});

	it("waits for a waker woken later, and is not polled before", async () => {
		let polls = 0;
		let wakeLater: (() => void) | undefined;
		const future = fromCoroutine(function* (context: Context) {
			polls += 1;
			wakeLater = () => wake(context.waker);
			yield undefined;
			polls += 1;
			return "done";
		});
		const settled = promise(future);
		await Promise.resolve();
		await Promise.resolve();
		expect(polls).toBe(1);
		wakeLater?.();
		await expect(settled).resolves.toBe("done");
		expect(polls).toBe(2);
	});

	it("rejects with the panic that ends the future", async () => {
		const future = fromCoroutine<number>(function* () {
			yield* [];
			return panic("no value");
		});
		await expect(promise(future)).rejects.toEqual(new RustPanic("no value"));
	});
});

describe("a promised future taken back", () => {
	it("is polled by its taker alone, though nothing wakes it", async () => {
		let polls = 0;
		const future = fromCoroutine(function* () {
			while (polls < 3) {
				polls += 1;
				yield undefined;
			}
			return "ready";
		});
		const settled = promise(future);
		const taken = promisedFuture(settled);
		expect(taken).toBe(future);
		expect(drive(taken)).toBe("ready");
		expect(polls).toBe(3);
		await Promise.resolve();
		expect(polls).toBe(3);
		expect(promisedFuture(settled)).toBeNull();
		expect(promisedFuture("not a promise")).toBeNull();
	});
});
