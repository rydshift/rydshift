// The descriptors of `std::os::fd`. An `OwnedFd`, a `BorrowedFd`, an end of a pipe, the program's
// end of a child's stream and a `File` are all one `File` object, so each is made of another as it
// is, and a `BorrowedFd` is the object it was borrowed of.
//
// The host gives a program no `dup`, so a clone reads and writes through the descriptor it was
// cloned of, and an end of a pipe is the worker's. Each is known by a number of its own all the
// same, as Rust's is: one the system gives the null device, opened the first time it is asked.

import { hosted, unsupported } from "../env/host.ts";
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import type { IoError } from "../io/error.ts";
import type { Location } from "../lang/location.ts";
import { FORMATTED, panic } from "../lang/panic.ts";
import type { Debug } from "../lang/traits.ts";
import { Debug as DebugI32 } from "../num/integer/namespaces/i32.ts";
import { ofText } from "../path/os-str.ts";
import { ChildPipe } from "../process/child-pipe.ts";
import { asked, descriptors } from "../process/descriptors.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { Description, dropFile, File, fileTryClone, numbered } from "./file.ts";
import { HOST_OS, hostFs } from "./host.ts";

const S_IFMT = 0o170000;
const S_IFREG = 0o100000;
const S_IFBLK = 0o060000;
const S_IFCHR = 0o020000;

/** What `open`'s flags say of a descriptor, as Linux numbers them in `/proc`. */
const ACCESS_MODE = 3;
const WRITE_ONLY = 1;
const READ_ONLY = 0;
const APPEND = 0o2000;

/** The number the program knows `file`'s descriptor by. */
export function numberOf(file: File): number {
	if (file.own) return file.fd;
	if (file.reserved !== undefined) return file.reserved;
	const fs = hostFs();
	// A process with no descriptor left has none to number it by but the one it uses.
	const opened = hosted(() => fs?.openSync("/dev/null", 0, 0) ?? file.fd);
	if (!opened.ok) return file.fd;
	file.reserved = opened.value;
	return opened.value;
}

/** `as_raw_fd` and `into_raw_fd`: the number, by which the program may ask for it again. */
export function descriptorNumber(file: File): number {
	const number = numberOf(file);
	// What the program holds may be given another value whole, and the number stays this one's.
	numbered.set(number, file.again());
	return number;
}

/** The flags `fd` was opened with, where the system tells them. */
function flagsOf(fd: number): number | undefined {
	if (HOST_OS !== "linux" && HOST_OS !== "android") return undefined;
	const told = hosted(() => hostFs()?.readFileSync(`/proc/self/fdinfo/${fd}`));
	const found = told.ok && told.value !== undefined ? /^flags:\s*(\d+)/m.exec(new TextDecoder().decode(told.value)) : null;
	return found?.[1] === undefined ? undefined : Number.parseInt(found[1], 8);
}

/** The process's own descriptor `fd`, which the runtime did not open. */
function hostDescriptor(fd: number): File {
	const stats = hosted(() => hostFs()?.fstatSync(fd, { bigint: true }));
	const kind = stats.ok && stats.value !== undefined ? Number(stats.value.mode) & S_IFMT : 0;
	const flags = flagsOf(fd);
	const access = flags === undefined ? undefined : flags & ACCESS_MODE;
	const description = new Description(flags !== undefined && (flags & APPEND) !== 0, kind === S_IFREG || kind === S_IFBLK);
	// Others hold it open too, and move its offset.
	description.kernel = undefined;
	return new File(fd, description, ofText(`/dev/fd/${fd}`), access !== WRITE_ONLY, access !== READ_ONLY);
}

/** `from_raw_fd`: what the descriptor `number` is, which the caller owns. */
export function descriptorFromNumber(number: number, location: Location): File {
	if (number === -1) panic("fd != -1", FORMATTED, "report", location);
	return numbered.get(number)?.again() ?? hostDescriptor(number);
}

/** A standard stream of the process, which no drop of a clone closes. */
const standard = new Map<number, File>();

export function standardStream(fd: number): File {
	const held = standard.get(fd) ?? hostDescriptor(fd);
	standard.set(fd, held);
	return held;
}

/** `BorrowedFd::borrow_raw`: the descriptor `number`, which another owns. */
export function descriptorBorrowRaw(number: number, location: Location): File {
	return number >= 0 && number <= 2 && !numbered.has(number) ? standardStream(number) : descriptorFromNumber(number, location);
}

/** `try_clone` of a pipe's end and of an `OwnedFd`, and `try_clone_to_owned`. */
export const descriptorTryClone = fileTryClone;

/** The drop of whatever owns a descriptor. */
export const dropDescriptor = dropFile;

/** The worker's ends of a pipe it made, the one read first. */
export function pipeEnds(client: NonNullable<ReturnType<typeof descriptors>>): Result<[File, File], IoError> {
	const made = asked(client, { op: "pipe", flags: 0 });
	if (!made.ok) return made;
	const [reading = -1, writing = -1] = made.value.numbers.map(Number);
	return ok([endOf(new ChildPipe(client, reading), true), endOf(new ChildPipe(client, writing), false)]);
}

function endOf(pipe: ChildPipe, reading: boolean): File {
	return new File(pipe.fd, new Description(false, false), [], reading, !reading, pipe, false);
}

/** `io::pipe`. */
export function pipe(): Result<[File, File], IoError> {
	const client = descriptors();
	return client === undefined ? err(unsupported()) : pipeEnds(client);
}

interface Terminals {
	isatty(fd: number): boolean;
}

declare const process: { getBuiltinModule?(name: "node:tty"): Terminals } | undefined;

/** `is_terminal` of the descriptor `fd`. */
function terminal(fd: number): boolean {
	const stats = hosted(() => hostFs()?.fstatSync(fd, { bigint: true }));
	if (!stats.ok || stats.value === undefined || (Number(stats.value.mode) & S_IFMT) !== S_IFCHR) return false;
	return typeof process !== "undefined" && process.getBuiltinModule?.("node:tty").isatty(fd) === true;
}

export const descriptorIsTerminal = (file: File): boolean => file.pipe === undefined && terminal(file.fd);

/** A record of `AsFd`, and of each trait of a descriptor's number. */
export interface AsFd<T> {
	asFd(value: T): File;
}

export interface AsRawFd<T> {
	asRawFd(value: T): number;
}

export interface FromRawFd<T> {
	fromRawFd(number: number, location: Location): T;
}

export interface IntoRawFd<T> {
	intoRawFd(value: T): number;
}

export interface IsTerminal<T> {
	isTerminal(value: T): boolean;
}

/** The records of whatever holds a descriptor. */
export const HeldAsFd: AsFd<File> = { asFd: (file) => file };
export const HeldAsRawFd: AsRawFd<File> = { asRawFd: descriptorNumber };
export const HeldFromRawFd: FromRawFd<File> = { fromRawFd: descriptorFromNumber };
export const HeldIntoRawFd: IntoRawFd<File> = { intoRawFd: descriptorNumber };
export const HeldIsTerminal: IsTerminal<File> = { isTerminal: descriptorIsTerminal };

/** The records of a number itself, a `RawFd`. */
export const NumberAsRawFd: AsRawFd<number> = { asRawFd: (number) => number };
/** A number's `from_raw_fd` checks nothing, and is called without a location. */
export const NumberFromRawFd: { fromRawFd(number: number): number } = { fromRawFd: (number) => number };
export const NumberIntoRawFd: IntoRawFd<number> = { intoRawFd: (number) => number };

/** The records of a standard stream of the process and of a lock of one. */
const asStandard = (fd: number): AsFd<unknown> => ({ asFd: () => standardStream(fd) });
const standardNumber = (fd: number): AsRawFd<unknown> => ({ asRawFd: () => fd });
const standardTerminal = (fd: number): IsTerminal<unknown> => ({ isTerminal: () => terminal(fd) });

export const StdinAsFd = asStandard(0);
export const StdoutAsFd = asStandard(1);
export const StderrAsFd = asStandard(2);
export const StdinAsRawFd = standardNumber(0);
export const StdoutAsRawFd = standardNumber(1);
export const StderrAsRawFd = standardNumber(2);
export const StdinIsTerminal = standardTerminal(0);
export const StdoutIsTerminal = standardTerminal(1);
export const StderrIsTerminal = standardTerminal(2);

/** `OwnedFd { fd }` and `BorrowedFd { fd }`. */
const debugDescriptor = (name: string): Debug<File> => ({
	fmt: (file, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, name), "fd", numberOf(file), DebugI32)),
});

export const DebugOwnedFd = debugDescriptor("OwnedFd");
export const DebugBorrowedFd = debugDescriptor("BorrowedFd");

/** The `FileDesc` the system's own types hold a descriptor in. */
export const DebugFileDesc: Debug<File> = {
	fmt: (file, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "FileDesc"), file, DebugOwnedFd)),
};

/** `PipeReader(FileDesc(OwnedFd { fd }))`, and a writer's. */
const debugPipeEnd = (name: string): Debug<File> => ({
	fmt: (file, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, name), file, DebugFileDesc)),
});

export const DebugPipeReader = debugPipeEnd("PipeReader");
export const DebugPipeWriter = debugPipeEnd("PipeWriter");

/** `ChildStdin { .. }` and its like, which say nothing of the pipe. */
const debugPipe = (name: string): Debug<File> => ({
	fmt: (_file, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, name)),
});

export const DebugChildStdin = debugPipe("ChildStdin");
export const DebugChildStdout = debugPipe("ChildStdout");
export const DebugChildStderr = debugPipe("ChildStderr");

/** A `BorrowedFd` lends the one descriptor however often it is copied. */
export const CloneBorrowedFd = { clone: (file: File): File => file };
