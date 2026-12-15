// `process::Child`: a child the program started and runs beside, through the worker that holds its
// pipes, and what a command run to its end does where the host cannot hand a stream itself.

import { unsupported } from "../env/host.ts";
import { debugStruct, fieldDebugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import { DebugChildStderr, DebugChildStdin, DebugChildStdout, pipeEnds } from "../fs/descriptors.ts";
import { dropFile, type File } from "../fs/file.ts";
import { lent } from "../fs/offsets.ts";
import type { IoError } from "../io/error.ts";
import type { SystemClient } from "../island/system/client.ts";
import { EVENT_BYTES } from "../island/system/poll.ts";
import { StreamKind } from "../island/system/protocol.ts";
import type { Debug } from "../lang/traits.ts";
import { Debug as DebugOption, type Option, some } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import type { Command } from "./command.ts";
import { asked, descriptors } from "./descriptors.ts";
import type { ExitStatus } from "./exit-status.ts";
import { type Handed, handed } from "./handed.ts";
import { type Output, written } from "./output.ts";
import type { Stdio } from "./stdio.ts";

const SIGKILL = 9;
/** The flags of a request: that the program is searched for in the child's environment, that it
 * names a directory, a user and a group, that the child starts a session, and that it names the
 * path the program's own environment has. */
const SAW_PATH = 1;
const HAS_CWD = 2;
const HAS_UID = 4;
const HAS_GID = 8;
const SETSID = 16;
const HAS_OWN_PATH = 32;

/** The child itself, and its wait status once it was waited for. */
class Process {
	status: ExitStatus | undefined = undefined;

	constructor(
		readonly client: SystemClient,
		readonly id: number,
	) {}

	/** Its status, waited for where `block` says; none while it runs. */
	wait(block: boolean): Result<ExitStatus | undefined, IoError> {
		if (this.status !== undefined) return ok(this.status);
		const answer = asked(this.client, { op: "wait", id: this.id, block });
		if (!answer.ok) return answer;
		const status = Number(answer.value.numbers[0] ?? -1n);
		if (status >= 0) this.status = status;
		return ok(this.status);
	}
}

/** `process::Child`: the program's end of each stream it piped, and the child. */
export interface Child {
	stdin: Option<File>;
	stdout: Option<File>;
	stderr: Option<File>;
	readonly process: Process;
}

/** The request the worker reads: its numbers little-endian, each text after its length. */
function request(given: Handed, command: Command): Uint8Array {
	const sawPath = command.changedPath();
	const encoder = new TextEncoder();
	const bytes: number[] = [];
	const number = (value: number): undefined => {
		bytes.push(value & 0xff, (value >>> 8) & 0xff, (value >>> 16) & 0xff, (value >>> 24) & 0xff);
	};
	const text = (value: string): undefined => {
		const encoded = encoder.encode(value);
		number(encoded.length);
		for (const byte of encoded) bytes.push(byte);
	};
	const texts = (values: readonly string[]): undefined => {
		number(values.length);
		values.forEach(text);
	};
	number(
		(sawPath ? SAW_PATH : HAS_OWN_PATH)
			| (given.cwd === undefined ? 0 : HAS_CWD)
			| (command.uid === undefined ? 0 : HAS_UID)
			| (command.gid === undefined ? 0 : HAS_GID)
			| (command.setsid ? SETSID : 0),
	);
	number(command.uid ?? 0);
	number(command.gid ?? 0);
	text(given.program);
	texts([given.called, ...given.args]);
	if (given.cwd !== undefined) text(given.cwd);
	if (!sawPath) text(given.search);
	texts(Object.entries(given.env).map(([key, value]) => `${key}=${value}`));
	return Uint8Array.from(bytes);
}

/** What a file is to a child: its descriptor as it is where the two can share its offset, and
 * otherwise the worker's, which moves the child's bytes at the program's. */
function fileStream(client: SystemClient, file: File): Result<readonly [number, number], IoError> {
	if (file.pipe !== undefined) return ok([StreamKind.DESCRIPTOR, file.pipe.fd]);
	if (lent(file)) return ok([StreamKind.HOST, file.fd]);
	const { description } = file;
	if (description.pumped === undefined) {
		const call = { op: "adopt", fd: file.fd, offset: description.offset, reads: file.readable, writes: file.writable, append: description.append } as const;
		const adopted = asked(client, call);
		if (!adopted.ok) return adopted;
		const fd = Number(adopted.value.numbers[0] ?? -1n);
		description.pumped = {
			fd,
			tell: () => client.call({ op: "tell", fd }).numbers[0] ?? 0n,
			move(to) {
				client.call({ op: "seek", fd, offset: to, whence: 0 });
			},
			close() {
				client.call({ op: "close", fd });
			},
		};
	}
	return ok([StreamKind.DESCRIPTOR, description.pumped.fd]);
}

/** Closes each of `ends` that is there. */
function closed(ends: readonly Option<File>[]): undefined {
	for (const end of ends) if (end !== null) dropFile(end);
}

/** The child of `command` started, each stream it was not told of as `fallback` and standard
 * input as `stdin`. */
export function spawned(command: Command, fallback: Stdio, stdin: Stdio): Result<Child, IoError> {
	const given = handed(command, fallback, stdin);
	if (!given.ok) return given;
	const client = descriptors();
	if (client === undefined) return err(unsupported());
	// The program's end of each pipe, and the child's, which closes here once the child has it.
	const own: Option<File>[] = [];
	const theirs: File[] = [];
	const streams: number[] = [];
	const started = ((): Result<Process, IoError> => {
		for (const [slot, stream] of given.value.streams.entries()) {
			let end: Option<File> = null;
			if (stream === "inherit") streams.push(StreamKind.INHERITED, 0);
			else if (stream === "ignore") streams.push(StreamKind.NULL, 0);
			else if (stream === "pipe") {
				const made = pipeEnds(client);
				if (!made.ok) return made;
				const [reading, writing] = made.value;
				const child = slot === 0 ? reading : writing;
				theirs.push(child);
				end = some(slot === 0 ? writing : reading);
				streams.push(StreamKind.DESCRIPTOR, child.fd);
			} else if (stream.kind === "file") {
				const file = fileStream(client, stream.file);
				if (!file.ok) return file;
				streams.push(...file.value);
			} else streams.push(StreamKind.DESCRIPTOR, stream.fd);
			own.push(end);
		}
		const answer = asked(client, { op: "spawn", request: request(given.value, command), streams });
		return answer.ok ? ok(new Process(client, Number(answer.value.numbers[0] ?? 0n))) : answer;
	})();
	for (const end of theirs) dropFile(end);
	if (!started.ok) {
		closed(own);
		return started;
	}
	const [input = null, output = null, error = null] = own;
	return ok({ stdin: input, stdout: output, stderr: error, process: started.value });
}

/** `spawn`: every stream inherited unless told otherwise. */
export const commandSpawn = (command: Command): Result<Child, IoError> => spawned(command, "inherit", "inherit");

export const childId = (child: Child): number => child.process.id;

/** `kill`: a child that was waited for is gone, and nothing is asked of it. */
export const childKill = (child: Child): Result<undefined, IoError> => childSendSignal(child, SIGKILL);

/** Sends `signal` to the child, or to the group it leads where `group` says. */
function signalled(child: Child, signal: number, group: boolean): Result<undefined, IoError> {
	const { client, id, status } = child.process;
	if (status !== undefined) return ok(undefined);
	const answer = asked(client, { op: "signal", id, signal, group });
	return answer.ok ? ok(undefined) : answer;
}

export const childSendSignal = (child: Child, signal: number): Result<undefined, IoError> => signalled(child, signal, false);
export const childSendProcessGroupSignal = (child: Child, signal: number): Result<undefined, IoError> => signalled(child, signal, true);
export const childKillProcessGroup = (child: Child): Result<undefined, IoError> => signalled(child, SIGKILL, true);

/** `drop(self.stdin.take())`. */
function closeInput(child: Child): undefined {
	closed([child.stdin]);
	child.stdin = null;
}

export function childWait(child: Child): Result<ExitStatus, IoError> {
	closeInput(child);
	const status = child.process.wait(true);
	return status.ok ? ok(status.value ?? 0) : status;
}

export function childTryWait(child: Child): Result<Option<ExitStatus>, IoError> {
	const status = child.process.wait(false);
	return status.ok ? ok(status.value ?? null) : status;
}

/** What each of `pipes` gives until nothing more is written to it, both read as they come. */
function drained(ends: readonly File[]): Uint8Array[] {
	const pipes = ends.flatMap(({ pipe }) => pipe ?? []);
	const chunks: Uint8Array[][] = pipes.map(() => []);
	const reading = new Map(pipes.entries());
	while (reading.size > 0) {
		let ready = [...reading.keys()];
		const [first] = reading.values();
		if (first !== undefined && ready.length > 1) {
			const fds = [...reading].map(([index, pipe]) => ({ index, fd: pipe.fd, write: false }));
			const polled = first.client.call({ op: "poll", fds, timeout: null }, fds.length * EVENT_BYTES);
			const events = new DataView(polled.bytes.buffer, polled.bytes.byteOffset, polled.bytes.byteLength);
			ready = Array.from({ length: polled.bytes.length / EVENT_BYTES }, (_, at) => events.getUint32(at * EVENT_BYTES, true));
		}
		for (const index of ready) {
			const read = reading.get(index)?.read(Number.MAX_SAFE_INTEGER);
			if (read === undefined) continue;
			// Nothing but a defect of the worker fails a read of a pipe it holds.
			if (!read.ok) throw new Error("the worker of the program's children lost a pipe");
			if (read.value.length === 0) reading.delete(index);
			else chunks[index]?.push(read.value);
		}
	}
	return chunks.map((held) => {
		const all = new Uint8Array(held.reduce((total, chunk) => total + chunk.length, 0));
		let at = 0;
		for (const chunk of held) {
			all.set(chunk, at);
			at += chunk.length;
		}
		return all;
	});
}

/** `wait_with_output`: what the child writes to each pipe left in it, read to its end, then its
 * status. Each vector grows as it would reading a pipe that held all of it. */
export function childWaitWithOutput(child: Child): Result<Output, IoError> {
	closeInput(child);
	const { stdout, stderr } = child;
	const bytes = drained([stdout, stderr].filter((pipe) => pipe !== null));
	const out = written(stdout === null ? null : (bytes[0] ?? null));
	const error = written(stderr === null ? null : (bytes[stdout === null ? 0 : 1] ?? null));
	dropChild(child);
	const status = childWait(child);
	return status.ok ? ok({ status: status.value, stdout: out, stderr: error }) : status;
}

/** The drop: each pipe left closes, and the child runs on. */
export function dropChild(child: Child): undefined {
	closed([child.stdin, child.stdout, child.stderr]);
}

export const DebugChild: Debug<Child> = {
	fmt(child, formatter) {
		let builder = fieldDebugStruct(debugStruct(formatter, "Child"), "stdin", child.stdin, DebugOption(DebugChildStdin));
		builder = fieldDebugStruct(builder, "stdout", child.stdout, DebugOption(DebugChildStdout));
		builder = fieldDebugStruct(builder, "stderr", child.stderr, DebugOption(DebugChildStderr));
		return finishNonExhaustiveDebugStruct(builder);
	},
};
