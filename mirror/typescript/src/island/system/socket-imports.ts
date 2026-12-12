// The module `rydshift_sockets`, which the island's C library makes its sockets, resolves names
// and makes pipes through (`sockets.c` of the driver), and the calls of the module `rydshift` that
// read and change the process's working directory, find the account's home, name the system and
// count its processors, set a file's mode and owner, and carry what WASI's calls have no room
// for: the mode a file is created with and the rest of a file's status.

import { errnoOf } from "./answer.ts";
import { hostHome, hostProcess } from "../../env/host.ts";
import { buffer, place } from "../memory.ts";
import { STORAGE_LENGTH, V6_LENGTH } from "./addresses.ts";
import type { Answered } from "./client.ts";
import { EAI_SYSTEM, resolveMessage } from "./eai.ts";
import { ask, guarded, pathAt, type Reach, writeBytes, writeU64 } from "./imports.ts";
import { osModule } from "./node.ts";
import { type Call, Errno } from "./protocol.ts";
import type { ThreadFiles } from "./thread-files.ts";

const U32_BYTES = 4;
const LARGEST_READ = 16 * 1024 * 1024;
const encoder = new TextEncoder();

function readU32(memory: WebAssembly.Memory, at: bigint): number {
	const where = place(at);
	return new DataView(buffer(memory, where + U32_BYTES)).getUint32(where, true);
}

function writeU32(memory: WebAssembly.Memory, at: bigint, value: number): undefined {
	const where = place(at);
	new DataView(buffer(memory, where + U32_BYTES)).setUint32(where, value, true);
	return undefined;
}

function writeI32(memory: WebAssembly.Memory, at: bigint, value: number): undefined {
	const where = place(at);
	new DataView(buffer(memory, where + U32_BYTES)).setInt32(where, value, true);
	return undefined;
}

function numberOf(answered: Answered, index: number): bigint {
	return answered.numbers[index] ?? 0n;
}

export function socketImports(reach: Reach) {
	const memory = (): WebAssembly.Memory => reach.memory();
	const plain = (call: Call): number => guarded(reach, () => ask(reach, call).errno);
	/** Writes as much of an address answered as the island's room at `at` holds, and its whole length at `lengthAt`. */
	const address = (call: Call, at: bigint, lengthAt: bigint): number => guarded(reach, () => {
		const answered = ask(reach, call);
		if (answered.errno !== Errno.SUCCESS) return answered.errno;
		writeBytes(memory(), at, answered.bytes.subarray(0, readU32(memory(), lengthAt)));
		writeU32(memory(), lengthAt, answered.bytes.length);
		return Errno.SUCCESS;
	});
	/** Writes the two descriptors of a pipe or a socket pair answered at `at`. */
	const ends = (answered: Answered, at: bigint): number => {
		if (answered.errno !== Errno.SUCCESS) return answered.errno;
		writeI32(memory(), at, Number(numberOf(answered, 0)));
		writeI32(memory(), at + 4n, Number(numberOf(answered, 1)));
		return Errno.SUCCESS;
	};
	return {
		open: (family: number, type: number, protocol: number, at: bigint) => guarded(reach, () => {
			const answered = ask(reach, { op: "socket", family, type, protocol });
			if (answered.errno === Errno.SUCCESS) writeI32(memory(), at, Number(numberOf(answered, 0)));
			return answered.errno;
		}),
		connect: (fd: number, at: bigint, length: number) => plain({ op: "connect", fd, address: pathAt(memory(), at, BigInt(length)) }),
		bind: (fd: number, at: bigint, length: number) => plain({ op: "bind", fd, address: pathAt(memory(), at, BigInt(length)) }),
		listen: (fd: number, backlog: number) => plain({ op: "listen", fd, backlog }),
		accept: (fd: number, flags: number, acceptedAt: bigint, at: bigint, lengthAt: bigint) => guarded(reach, () => {
			const answered = ask(reach, { op: "accept", fd, flags });
			if (answered.errno !== Errno.SUCCESS) return answered.errno;
			writeI32(memory(), acceptedAt, Number(numberOf(answered, 0)));
			writeBytes(memory(), at, answered.bytes.subarray(0, readU32(memory(), lengthAt)));
			writeU32(memory(), lengthAt, answered.bytes.length);
			return Errno.SUCCESS;
		}),
		local_address: (fd: number, at: bigint, lengthAt: bigint) => address({ op: "local_address", fd }, at, lengthAt),
		peer_address: (fd: number, at: bigint, lengthAt: bigint) => address({ op: "peer_address", fd }, at, lengthAt),
		send: (fd: number, data: bigint, length: bigint, flags: number, at: bigint, addressLength: number, sentAt: bigint) => guarded(reach, () => {
			const to = at === 0n ? null : pathAt(memory(), at, BigInt(addressLength));
			const answered = ask(reach, { op: "send", fd, data: pathAt(memory(), data, length), flags, address: to });
			if (answered.errno === Errno.SUCCESS) writeU64(memory(), sentAt, numberOf(answered, 0));
			return answered.errno;
		}),
		receive: (fd: number, data: bigint, length: bigint, flags: number, at: bigint, lengthAt: bigint, receivedAt: bigint) => guarded(reach, () => {
			const room = Math.min(LARGEST_READ, place(length));
			const answered = ask(reach, { op: "receive", fd, capacity: room, flags }, room + STORAGE_LENGTH);
			if (answered.errno !== Errno.SUCCESS) return answered.errno;
			const copied = Number(numberOf(answered, 1));
			writeBytes(memory(), data, answered.bytes.subarray(0, copied));
			const from = answered.bytes.subarray(copied);
			writeBytes(memory(), at, from.subarray(0, readU32(memory(), lengthAt)));
			writeU32(memory(), lengthAt, from.length);
			writeU64(memory(), receivedAt, numberOf(answered, 0));
			return Errno.SUCCESS;
		}),
		shutdown: (fd: number, how: number) => plain({ op: "shutdown", fd, how }),
		get_option: (fd: number, level: number, name: number, at: bigint, lengthAt: bigint) => guarded(reach, () => {
			const answered = ask(reach, { op: "get_option", fd, level, name });
			if (answered.errno !== Errno.SUCCESS) return answered.errno;
			const given = answered.bytes.subarray(0, readU32(memory(), lengthAt));
			writeBytes(memory(), at, given);
			writeU32(memory(), lengthAt, given.length);
			return Errno.SUCCESS;
		}),
		set_option: (fd: number, level: number, name: number, at: bigint, length: number) =>
			plain({ op: "set_option", fd, level, name, value: pathAt(memory(), at, BigInt(length)) }),
		resolve: (node: bigint, nodeLength: bigint, service: bigint, serviceLength: bigint, family: number, type: number, flags: number, found: bigint, capacity: bigint, countAt: bigint, errorAt: bigint) =>
			guarded(reach, () => {
				const answered = ask(reach, {
					op: "resolve",
					node: node === 0n ? null : pathAt(memory(), node, nodeLength),
					service: service === 0n ? null : pathAt(memory(), service, serviceLength),
					family,
					type,
					flags,
					capacity: place(capacity),
				}, place(capacity) * V6_LENGTH);
				if (answered.errno !== Errno.SUCCESS) {
					writeI32(memory(), errorAt, answered.errno);
					return EAI_SYSTEM;
				}
				const code = Number(numberOf(answered, 0));
				const count = numberOf(answered, 1);
				writeI32(memory(), errorAt, Number(numberOf(answered, 2)));
				writeU64(memory(), countAt, count);
				if (code === 0 && count <= capacity) writeBytes(memory(), found, answered.bytes);
				return code;
			}),
		resolve_message: (code: number, at: bigint, capacity: bigint, lengthAt: bigint) => guarded(reach, () => {
			const text = resolveMessage(code);
			writeBytes(memory(), at, text.subarray(0, place(capacity)));
			writeU64(memory(), lengthAt, BigInt(text.length));
			return Errno.SUCCESS;
		}),
		pipe: (flags: number, at: bigint) => ends(ask(reach, { op: "pipe", flags }), at),
		pair: (family: number, type: number, protocol: number, at: bigint) => ends(ask(reach, { op: "pair", family, type, protocol }), at),
	};
}

/** The processors the program may run on at once, as the host counts them; one where it does not. */
function processors(): number {
	const counted = osModule()?.availableParallelism() ?? (typeof navigator === "undefined" ? undefined : navigator.hardwareConcurrency);
	return counted ?? 1;
}

/** The calls of the module `rydshift` on the process's working directory and its program, the system, a file's mode and owner, and the account's home. */
export function directoryImports(reach: Reach, files: ThreadFiles) {
	const memory = (): WebAssembly.Memory => reach.memory();
	/** Writes as much of the text `read` gives as `capacity` holds, and its whole length: unsupported where it gives none. */
	const gives = (read: () => string | undefined) => (at: bigint, capacity: bigint, lengthAt: bigint) =>
		guarded(reach, () => {
			let text: string | undefined;
			try {
				text = read();
			} catch (error) {
				return errnoOf(error);
			}
			if (text === undefined) return Errno.NOTSUP;
			const bytes = encoder.encode(text);
			writeBytes(memory(), at, bytes.subarray(0, place(capacity)));
			writeU64(memory(), lengthAt, BigInt(bytes.length));
			return Errno.SUCCESS;
		});
	return {
		current_directory: gives(() => hostProcess()?.cwd()),
		/** The name of the system the program runs on. */
		host_name: gives(() => osModule()?.hostname()),
		processors,
		change_directory: (at: bigint, length: bigint) => guarded(reach, () => {
			const host = hostProcess();
			if (host === undefined) return Errno.NOTSUP;
			try {
				host.chdir(new TextDecoder().decode(pathAt(memory(), at, length)));
			} catch (error) {
				return errnoOf(error);
			}
			return Errno.SUCCESS;
		}),
		/** The mode of the file at `path` under the directory `fd`, or of `fd` where there is no path. */
		change_mode: (fd: number, path: bigint, length: bigint, mode: number, follow: number) =>
			guarded(reach, () => ask(reach, path === 0n ? { op: "fchmod", fd, mode } : { op: "chmod", at: fd, path: pathAt(memory(), path, length), mode, follow: follow !== 0 }).errno),
		/** The owner and group of the file at `path` under the directory `fd`, or of `fd` where there is no path. */
		change_owner: (fd: number, path: bigint, length: bigint, owner: number, group: number, follow: number) =>
			guarded(reach, () => ask(reach, path === 0n
				? { op: "fchown", fd, owner: owner >>> 0, group: group >>> 0 }
				: { op: "chown", at: fd, path: pathAt(memory(), path, length), owner: owner >>> 0, group: group >>> 0, follow: follow !== 0 }).errno),
		/** `flock` of `fd`: Linux's operation `operation`, which the host's lock takes. */
		lock: (fd: number, operation: number) => guarded(reach, () => ask(reach, { op: "lock", fd, operation }).errno),
		/** The mode the thread's next `path_open` or `path_create_directory` creates with. */
		creation_mode: (mode: number): undefined => files.creating(mode >>> 0),
		/** Writes the owner, group, device, block size and blocks of the last file the thread read the status of. */
		stat_rest: (at: bigint): undefined => {
			const where = place(at);
			const view = new DataView(buffer(memory(), where + files.rest.length * 8));
			files.rest.forEach((value, index) => view.setBigUint64(where + index * 8, BigInt.asUintN(64, value), true));
			return undefined;
		},
		/** The program's own file, its links followed. */
		current_program: gives(() => {
			const host = hostProcess();
			const program = host?.argv[1];
			return program === undefined ? undefined : host?.getBuiltinModule?.("node:fs").realpathSync(program);
		}),
		/** The account's home, as much of it as `capacity` holds, and its length; -1 where it has none. */
		home_directory: (at: bigint, capacity: bigint): bigint => {
			try {
				const home = hostHome();
				if (home === undefined) return -1n;
				const bytes = encoder.encode(home);
				writeBytes(memory(), at, bytes.subarray(0, place(capacity)));
				return BigInt(bytes.length);
			} catch (error) {
				reach.fail(error);
				return -1n;
			}
		},
	};
}
