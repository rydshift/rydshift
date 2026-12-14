// `process::ChildStdin`, `ChildStdout` and `ChildStderr`: the program's end of a child's pipe,
// which the worker of `descriptors.ts` holds.

import { debugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import type { IoError } from "../io/error.ts";
import { placedReads, placedWrites } from "../io/places.ts";
import { appendToString, defaultReadExact, defaultReadToEnd, type IoReadRecord } from "../io/read/defaults.ts";
import { defaultWriteAllVectored, gathered, scattered } from "../io/vectored.ts";
import { defaultWriteAll, defaultWriteFmt, type IoWriteRecord } from "../io/write.ts";
import type { SystemClient } from "../island/system/client.ts";
import { CAPACITY } from "../island/system/pipes.ts";
import type { Debug } from "../lang/traits.ts";
import type { Ref } from "../lang/ref.ts";
import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import { arrayOf, length, type MutSlice, set, type Slice } from "../vec/indexing.ts";
import { asked } from "./descriptors.ts";

/** One end of a child's pipe, by the worker's descriptor of it. */
export class ChildPipe {
	private open = true;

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

export const dropChildStream = (pipe: ChildPipe): undefined => pipe.close();

function readInto(pipe: ChildPipe, buf: MutSlice<number>): Result<number, IoError> {
	const read = pipe.read(length(buf));
	if (!read.ok) return read;
	read.value.forEach((byte, index) => set(buf, index, byte));
	return ok(read.value.length);
}

/** `Read` of `ChildStdout` and `ChildStderr`. */
export const ChildPipeRead: IoReadRecord<ChildPipe | Ref<ChildPipe>, number> = placedReads<ChildPipe, number>({
	read: readInto,
	readBuf: (pipe, buf) => readInto(pipe, buf),
	readVectored: (pipe, buffers) => scattered(buffers, (into) => readInto(pipe, into)),
	isReadVectored: () => true,
	readExact: (pipe, buf) => defaultReadExact(ChildPipeRead, pipe, buf),
	readToEnd: (pipe, buf) => defaultReadToEnd(ChildPipeRead, pipe, buf),
	readToString: (pipe, buf) => appendToString(buf, (bytes) => defaultReadToEnd(ChildPipeRead, pipe, bytes)),
});

const writeFrom = (pipe: ChildPipe, bytes: Slice<number>): Result<number, IoError> => pipe.write(Uint8Array.from(arrayOf(bytes)));

/** `Write` of `ChildStdin` and `&ChildStdin`. */
export const ChildPipeWrite: IoWriteRecord<ChildPipe | Ref<ChildPipe>, number> = placedWrites<ChildPipe, number>({
	write: writeFrom,
	writeVectored: (pipe, buffers) => writeFrom(pipe, gathered(buffers)),
	isWriteVectored: () => true,
	flush: () => ok(undefined),
	writeAll: (pipe, bytes) => defaultWriteAll(ChildPipeWrite, pipe, bytes),
	writeAllVectored: (pipe, buffers) => defaultWriteAllVectored(ChildPipeWrite, pipe, buffers),
	writeFmt: (pipe, argumentsValue) => defaultWriteFmt(ChildPipeWrite, pipe, argumentsValue),
});

/** `ChildStdin { .. }` and its like, which say nothing of the pipe. */
const debugPipe = (name: string): Debug<ChildPipe> => ({
	fmt: (_pipe, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, name)),
});

export const DebugChildStdin = debugPipe("ChildStdin");
export const DebugChildStdout = debugPipe("ChildStdout");
export const DebugChildStderr = debugPipe("ChildStderr");
