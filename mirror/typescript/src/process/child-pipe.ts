// One end of a pipe the program made, or of a child's, which the worker of `descriptors.ts` holds.

import type { IoError } from "../io/error.ts";
import type { SystemClient } from "../island/system/client.ts";
import { CAPACITY } from "../island/system/pipes.ts";
import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import { asked } from "./descriptors.ts";

/** One end of a pipe, by the worker's descriptor of it. */
export class ChildPipe {
	private open = true;
	/** Its permissions, as `fstat` tells them, and when it was made. */
	mode = 0o600;
	readonly made = Date.now();

	constructor(
		readonly client: SystemClient,
		readonly fd: number,
	) {}

	/** Reads up to `capacity` bytes, waiting for one: none once nothing more is written. */
	read(capacity: number): Result<Uint8Array, IoError> {
		const room = Math.min(capacity, CAPACITY);
		const answer = asked(this.client, { op: "read", fd: this.fd, capacity: room, at: null }, room);
		return answer.ok ? ok(answer.value.bytes) : answer;
	}

	write(data: Uint8Array): Result<number, IoError> {
		const answer = asked(this.client, { op: "write", fd: this.fd, data, at: null });
		return answer.ok ? ok(Number(answer.value.numbers[0] ?? 0n)) : answer;
	}

	/** The drop: the end closes once. */
	close(): undefined {
		if (!this.open) return;
		this.open = false;
		this.client.call({ op: "close", fd: this.fd });
	}
}
