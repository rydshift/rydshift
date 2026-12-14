// What the worker moves between a child's pipes, which are the host's, and the island's pipes and
// files, which the worker holds: as the child writes and as it has room to read. What it has not
// moved yet when the process ends is moved first, as the system would hold it past that.

import { SUCCESS, type Answer } from "./answer.ts";
import { closeFile, readFile, writeFile } from "./files.ts";
import type { NodeReadable, NodeWritable } from "./node.ts";
import { CAPACITY } from "./pipes.ts";
import { Errno } from "./protocol.ts";
import { type FileEntry, type PipeEnd, until, Watched } from "./table.ts";

/** Whether each pump still has something to move once nothing more of the program runs. */
const unsettled = new Set<() => boolean>();
/** Changed as a pump moves something or ends. */
const pumping = new Watched();

/** Waits until what the program and its children handed each other reached whom it was for. */
export async function settle(): Promise<Answer> {
	await until([pumping], () => ![...unsettled].some((moves) => moves()));
	return SUCCESS;
}

/** How long a child's output that ended with it is waited for where another process still holds
 * the pipe, in milliseconds: what the child wrote is read as soon as the worker looks. */
const DRAINED = 20;

/** A child the island started, and its wait status once it ended. */
export class Child extends Watched {
	status: number | undefined = undefined;
	/** How many files the worker still writes the child's output to. */
	writing = 0;
}

/** Moves what the island writes to the pipe of `end` into the child's standard input. */
export function pumpIn(end: PipeEnd, stdin: NodeWritable): undefined {
	const pipe = end.pipe;
	pipe.readers += 1;
	let draining = false;
	let moving = false;
	let done = false;
	const finish = (): undefined => {
		if (done) return;
		done = true;
		pipe.watchers.delete(move);
		pipe.readers -= 1;
		pipe.changed();
	};
	// What another child writes to the pipe is this one's to read, however long it writes.
	const moves = (): boolean => stdin.writableLength > 0 || (!done && (pipe.chunks.length > 0 || pipe.pumped > 0));
	const gone = (): undefined => {
		finish();
		unsettled.delete(moves);
		pumping.changed();
	};
	unsettled.add(moves);
	const move = (): undefined => {
		if (done || draining || moving) return;
		moving = true;
		let moved = false;
		for (let chunk = pipe.chunks.shift(); chunk !== undefined; chunk = pipe.chunks.shift()) {
			pipe.size -= chunk.length;
			moved = true;
			if (!stdin.write(chunk, () => pumping.changed())) {
				draining = true;
				break;
			}
		}
		moving = false;
		if (pipe.writers === 0 && pipe.chunks.length === 0 && !draining) {
			stdin.end();
			finish();
		} else if (moved) pipe.changed();
	};
	stdin.on("drain", () => {
		draining = false;
		move();
	});
	// The child closed its input or ended: what the island writes now goes to no reader of this one.
	stdin.on("error", () => gone());
	stdin.on("close", () => gone());
	pipe.watchers.add(move);
	move();
	return undefined;
}

/** Moves what the child writes to `stream` into the pipe of `end`, as many bytes as it holds. */
export function pumpOut(end: PipeEnd, stream: NodeReadable): undefined {
	const pipe = end.pipe;
	pipe.writers += 1;
	pipe.pumped += 1;
	let paused = false;
	let done = false;
	const finish = (): undefined => {
		if (done) return;
		done = true;
		pipe.watchers.delete(watch);
		pipe.writers -= 1;
		pipe.pumped -= 1;
		pipe.changed();
		pumping.changed();
	};
	const watch = (): undefined => {
		if (done) return;
		// No end reads the pipe: the child's next write fails, as a write to a broken pipe does.
		if (pipe.readers === 0) {
			stream.destroy();
			finish();
		} else if (paused && pipe.size < CAPACITY) {
			paused = false;
			stream.resume();
		}
	};
	stream.on("data", (data) => {
		if (done) return;
		const chunk = Uint8Array.from(data);
		pipe.chunks.push(chunk);
		pipe.size += chunk.length;
		if (pipe.size >= CAPACITY) {
			paused = true;
			stream.pause();
		}
		pipe.changed();
	});
	stream.on("end", finish);
	stream.on("close", finish);
	stream.on("error", () => finish());
	pipe.watchers.add(watch);
	return undefined;
}

/** Feeds the child the file from its offset to its end, which moves the island's offset. */
export function fileIn(entry: FileEntry, stdin: NodeWritable): undefined {
	let done = false;
	entry.holders += 1;
	const finish = (): undefined => {
		if (done) return;
		done = true;
		closeFile(entry);
	};
	const moves = (): boolean => !done || stdin.writableLength > 0;
	const gone = (): undefined => {
		finish();
		unsettled.delete(moves);
		pumping.changed();
	};
	unsettled.add(moves);
	const move = (): undefined => {
		while (!done) {
			const answer = readFile(entry, CAPACITY, null);
			const read = Number(answer.numbers?.[0] ?? 0n);
			if (answer.errno !== Errno.SUCCESS || read === 0) {
				stdin.end();
				return finish();
			}
			if (!stdin.write(Uint8Array.from((answer.bytes ?? new Uint8Array()).subarray(0, read)), () => pumping.changed())) return undefined;
		}
	};
	stdin.on("drain", move);
	// The child closed its input, and reads no more of the file.
	stdin.on("error", () => gone());
	stdin.on("close", () => gone());
	move();
	return undefined;
}

/**
 * Writes what the child writes to `stream` to the file at the island's offset. The child is
 * waited for until what it wrote is in the file, where it would have been as it was written.
 */
export function fileOut(entry: FileEntry, stream: NodeReadable, kept: Child): undefined {
	let done = false;
	let held = true;
	let idle: ReturnType<typeof setTimeout> | undefined;
	entry.holders += 1;
	kept.writing += 1;
	const moves = (): boolean => held;
	unsettled.add(moves);
	const written = (): undefined => {
		if (done) return;
		done = true;
		kept.writing -= 1;
		kept.changed();
	};
	const finish = (): undefined => {
		written();
		clearTimeout(idle);
		kept.watchers.delete(ended);
		if (!held) return;
		held = false;
		closeFile(entry);
		unsettled.delete(moves);
		pumping.changed();
	};
	const wait = (): undefined => {
		clearTimeout(idle);
		idle = setTimeout(written, DRAINED);
	};
	const ended = (): undefined => {
		if (kept.status !== undefined && !done && idle === undefined) wait();
	};
	kept.watchers.add(ended);
	stream.on("end", () => finish());
	stream.on("close", () => finish());
	stream.on("data", (data) => {
		if (idle !== undefined && !done) wait();
		let chunk = Uint8Array.from(data);
		while (chunk.length > 0) {
			const answer = writeFile(entry, chunk, null);
			const written = Number(answer.numbers?.[0] ?? 0n);
			// The file takes no more: the child's next write fails, as a write that cannot be made does.
			if (answer.errno !== Errno.SUCCESS || written === 0) {
				stream.destroy();
				return;
			}
			chunk = chunk.subarray(written);
		}
	});
	stream.on("error", () => finish());
	return undefined;
}

/** Holds `end`, which the child can do nothing with, open as long as the child runs. */
export function holdEnd(end: PipeEnd, kept: Child): undefined {
	const { pipe } = end;
	const held = (by: number): undefined => {
		if (end.reading) pipe.readers += by;
		else pipe.writers += by;
		pipe.changed();
	};
	const ended = (): undefined => {
		if (kept.status === undefined) return;
		kept.watchers.delete(ended);
		held(-1);
	};
	held(1);
	kept.watchers.add(ended);
	return undefined;
}
