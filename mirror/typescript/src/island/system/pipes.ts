// The island's pipes, which the host keeps: Node makes none a program can hold both ends of.
// A pipe holds as many bytes as the system's does, a write past that waits or is cut short, and
// a read of an empty pipe waits for a write or for the last writer to close.

import { type Answer, gives, refused, SUCCESS } from "./answer.ts";
import { Errno, FdFlags } from "./protocol.ts";
import { Pipe, PipeEnd, type Table, until } from "./table.ts";

/** The bytes a pipe holds, as Linux's does. */
export const CAPACITY = 65_536;
/** `O_NONBLOCK` as `pipe2` is given it. */
const O_NONBLOCK = 4;

/** `pipe2`: the ends of a new pipe, its reading end first. */
export function makePipe(table: Table, flags: number): Answer {
	const pipe = new Pipe();
	const blocking = (flags & O_NONBLOCK) !== 0 ? FdFlags.NONBLOCK : 0;
	const reading = table.add(new PipeEnd(pipe, true, blocking));
	const writing = table.add(new PipeEnd(pipe, false, blocking));
	return gives([BigInt(reading), BigInt(writing)]);
}

export function pipeReadable(end: PipeEnd): boolean {
	return end.reading && (end.pipe.size > 0 || end.pipe.writers === 0);
}

export function pipeWritable(end: PipeEnd): boolean {
	return !end.reading && (end.pipe.size < CAPACITY || end.pipe.readers === 0);
}

function blocks(end: PipeEnd): boolean {
	return (end.flags & FdFlags.NONBLOCK) === 0;
}

/** Reads what the pipe holds, up to `capacity` bytes: none once every writer closed it. */
export async function readPipe(end: PipeEnd, capacity: number): Promise<Answer> {
	if (!end.reading) return refused(Errno.BADF);
	// A read of no bytes asks nothing of the pipe.
	if (capacity === 0) return gives([0n], new Uint8Array());
	const pipe = end.pipe;
	if (!pipeReadable(end)) {
		if (!blocks(end)) return refused(Errno.AGAIN);
		await until([pipe], () => pipeReadable(end));
	}
	const out = new Uint8Array(Math.min(capacity, pipe.size));
	let filled = 0;
	while (filled < out.length) {
		const chunk = pipe.chunks[0];
		if (chunk === undefined) break;
		const used = Math.min(chunk.length, out.length - filled);
		out.set(chunk.subarray(0, used), filled);
		filled += used;
		if (used === chunk.length) pipe.chunks.shift();
		else pipe.chunks[0] = chunk.subarray(used);
	}
	pipe.size -= filled;
	pipe.changed();
	return gives([BigInt(filled)], out);
}

/** Writes `data`: all of it where the pipe blocks, what fits where it does not, `EPIPE` with no reader. */
export async function writePipe(end: PipeEnd, data: Uint8Array): Promise<Answer> {
	if (end.reading) return refused(Errno.BADF);
	const pipe = end.pipe;
	let written = 0;
	while (written < data.length) {
		if (pipe.readers === 0) return written > 0 ? gives([BigInt(written)]) : refused(Errno.PIPE);
		const room = CAPACITY - pipe.size;
		if (room === 0) {
			if (!blocks(end)) return written > 0 ? gives([BigInt(written)]) : refused(Errno.AGAIN);
			await until([pipe], () => pipeWritable(end));
			continue;
		}
		const part = Uint8Array.from(data.subarray(written, written + room));
		pipe.chunks.push(part);
		pipe.size += part.length;
		written += part.length;
		pipe.changed();
	}
	return gives([BigInt(written)]);
}

export function closePipe(end: PipeEnd): Answer {
	if (end.reading) end.pipe.readers -= 1;
	else end.pipe.writers -= 1;
	end.pipe.changed();
	return SUCCESS;
}
