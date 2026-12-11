// The module `rydshift_process`, which the island's standard library starts, waits on and signals
// children through (`hosted_process.rs.txt` of the driver), and reads the process's ids and the
// layout of a wait status by.

import { hostProcess } from "../../env/host.ts";
import { APPLE_WAIT_STATUS, SIGNALS } from "../../process/exit-status.ts";
import { id } from "../../process/process.ts";
import { buffer, bytes, place } from "../memory.ts";
import { ask, guarded, type Reach, writeBytes } from "./imports.ts";
import { Errno } from "./protocol.ts";

/** A child's standard streams, each as a kind and a descriptor. */
const STREAM_WORDS = 6;
const WORD_BYTES = 4;
const encoder = new TextEncoder();

function setI32(memory: WebAssembly.Memory, at: bigint, value: number): undefined {
	const where = place(at);
	new DataView(buffer(memory, where + WORD_BYTES)).setInt32(where, value, true);
	return undefined;
}

export function processImports(reach: Reach) {
	const memory = (): WebAssembly.Memory => reach.memory();
	return {
		spawn: (request: bigint, length: bigint, streamsAt: bigint, idAt: bigint) => guarded(reach, () => {
			const where = place(streamsAt);
			const view = new DataView(buffer(memory(), where + STREAM_WORDS * WORD_BYTES));
			const streams = Array.from({ length: STREAM_WORDS }, (_, index) => view.getInt32(where + index * WORD_BYTES, true));
			const answered = ask(reach, { op: "spawn", request: bytes(memory(), place(request), place(length)).slice(), streams });
			if (answered.errno === Errno.SUCCESS) setI32(memory(), idAt, Number(answered.numbers[0] ?? 0n));
			return answered.errno;
		}),
		wait: (child: number, block: number, statusAt: bigint) => guarded(reach, () => {
			const answered = ask(reach, { op: "wait", id: child >>> 0, block: block !== 0 });
			if (answered.errno === Errno.SUCCESS) setI32(memory(), statusAt, Number(answered.numbers[0] ?? -1n));
			return answered.errno;
		}),
		signal: (child: number, signal: number, group: number) =>
			guarded(reach, () => ask(reach, { op: "signal", id: child >>> 0, signal, group: group !== 0 }).errno),
		process_id: (): number => id(),
		/** The parent's id; a page, which is the one process there is, has none but 0. */
		parent_id: (): number => hostProcess()?.ppid ?? 0,
		wait_layout: (): number => (APPLE_WAIT_STATUS ? 1 : 0),
		/** The name the host's system gives `signal`, as much of it as `capacity` holds, and its length. */
		signal_name: (signal: number, into: bigint, capacity: bigint): bigint => {
			const named = SIGNALS.find(([number]) => number === signal);
			if (named === undefined) return 0n;
			const text = encoder.encode(named[1]);
			writeBytes(memory(), into, text.subarray(0, place(capacity)));
			return BigInt(text.length);
		},
	};
}
