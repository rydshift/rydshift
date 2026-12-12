import { describe, expect, it } from "vitest";
import { control, ended, report, request, type Shared, spawnFromThread, start } from "../src/island/threads.ts";

/** What every thread of an island shares, over a module with nothing in it. */
function shared(): Shared {
	return {
		module: new WebAssembly.Module(new Uint8Array([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00])),
		memory: new WebAssembly.Memory({ initial: 1, maximum: 1, shared: true }),
		control: control(),
		system: undefined,
	};
}

const LIVE = 1;
const CLOSED = -1;

describe("the threads of an island", () => {
	it("start with no spawner running", () => {
		const words = control();
		expect([Atomics.load(words, 0), Atomics.load(words, LIVE)]).toStrictEqual([0, CLOSED]);
	});

	it("are asked for from a thread with the next id, the spawner told through the thread's port", async () => {
		const threads = shared();
		Atomics.store(threads.control, LIVE, 1);
		const channel = new MessageChannel();
		const asked = new Promise<unknown>((resolve) => {
			channel.port2.onmessage = (event) => resolve(event.data);
		});
		expect(spawnFromThread(threads, channel.port1, 77n)).toBe(1);
		expect(await asked).toStrictEqual({ kind: "spawn", id: 1, argument: 77n });
		expect(Atomics.load(threads.control, LIVE)).toBe(2);
		expect(spawnFromThread(threads, channel.port1, 78n)).toBe(2);
		channel.port1.close();
		channel.port2.close();
	});

	it("close a spawner that need not outlive them once the last ends, and keep one that must", () => {
		const threads = shared();
		Atomics.store(threads.control, LIVE, 2);
		const spawner = { shared: threads, persistent: false };
		expect(ended(spawner)).toBe(false);
		expect(ended(spawner)).toBe(true);
		expect(Atomics.load(threads.control, LIVE)).toBe(CLOSED);
		const page = { shared: shared(), persistent: true };
		Atomics.store(page.shared.control, LIVE, 1);
		expect(ended(page)).toBe(false);
		expect(Atomics.load(page.shared.control, LIVE)).toBe(0);
	});

	it("send one another only what they were meant to", () => {
		const threads = shared();
		expect(request({ kind: "spawn", id: 3, argument: 9n })).toStrictEqual({ kind: "spawn", id: 3, argument: 9n });
		expect(request({ kind: "ended" })).toStrictEqual({ kind: "ended" });
		expect(request({ kind: "start", shared: threads, persistent: true })).toStrictEqual({ kind: "start", shared: threads, persistent: true });
		expect(() => request({ kind: "spawn", id: "3" })).toThrow("never meant to be");
		expect(() => request({ kind: "start", shared: {}, persistent: true })).toThrow("never meant to be");
		expect(report({ kind: "aborted" })).toStrictEqual({ kind: "aborted" });
		expect(() => report("ready")).toThrow("never meant to");
		const channel = new MessageChannel();
		expect(start({ shared: threads, id: 1, argument: 2n, port: channel.port1 }).id).toBe(1);
		expect(() => start({ shared: threads, id: 1, argument: 2n })).toThrow("other than the thread to run");
		channel.port1.close();
		channel.port2.close();
	});
});
