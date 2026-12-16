import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { type Dyn, drop, type ErrorVtable, errorRecord } from "../lang/dyn.ts";
import type { Ordering } from "../cmp/cmp.ts";
import { type Hasher, writeIsize } from "../hash/hash.ts";
import type {
	Clone as CloneRecord, Debug as DebugRecord, Display as DisplayRecord, Hash as HashRecord, Ord as OrdRecord,
	PartialEq as PartialEqRecord, PartialOrd as PartialOrdRecord,
} from "../lang/traits.ts";
import { some } from "../option/option.ts";
import { DebugStr, DisplayStr } from "../str/records.ts";
import type { Option } from "../option/option.ts";
import type { Ref } from "../lang/ref.ts";
import { Debug as DebugI32 } from "../num/integer/namespaces/i32.ts";
import { OS_ERRORS, type OsErrorTable } from "./os-errors.ts";

export type ErrorKind =
	| "NotFound" | "PermissionDenied" | "ConnectionRefused" | "ConnectionReset"
	| "HostUnreachable" | "NetworkUnreachable" | "ConnectionAborted" | "NotConnected"
	| "AddrInUse" | "AddrNotAvailable" | "NetworkDown" | "BrokenPipe" | "AlreadyExists"
	| "WouldBlock" | "NotADirectory" | "IsADirectory" | "DirectoryNotEmpty"
	| "ReadOnlyFilesystem" | "StaleNetworkFileHandle" | "InvalidInput" | "InvalidData"
	| "TimedOut" | "WriteZero" | "StorageFull" | "NotSeekable" | "QuotaExceeded"
	| "FileTooLarge" | "ResourceBusy" | "ExecutableFileBusy" | "Deadlock" | "CrossesDevices"
	| "TooManyLinks" | "InvalidFilename" | "ArgumentListTooLong" | "Interrupted"
	| "Unsupported" | "UnexpectedEof" | "OutOfMemory" | "InProgress" | "FilesystemLoop"
	| "TooManyOpenFiles" | "InputOutputError" | "Other" | "Uncategorized";

type Repr =
	| { readonly tag: "Os"; readonly code: number }
	| { readonly tag: "Kind"; readonly kind: ErrorKind }
	| { readonly tag: "SimpleMessage"; readonly kind: ErrorKind; readonly message: string }
	| { readonly tag: "Custom"; readonly kind: ErrorKind; readonly error: Dyn<ErrorVtable> };

export class IoError {
	readonly repr: Repr;
	constructor(repr: Repr) { this.repr = repr; }
}

const descriptions: Readonly<Record<ErrorKind, string>> = {
	AddrInUse: "address in use", AddrNotAvailable: "address not available", AlreadyExists: "entity already exists",
	ArgumentListTooLong: "argument list too long", BrokenPipe: "broken pipe", ConnectionAborted: "connection aborted",
	ConnectionRefused: "connection refused", ConnectionReset: "connection reset", CrossesDevices: "cross-device link or rename",
	Deadlock: "deadlock", DirectoryNotEmpty: "directory not empty", ExecutableFileBusy: "executable file busy",
	FileTooLarge: "file too large", HostUnreachable: "host unreachable", Interrupted: "operation interrupted",
	InvalidData: "invalid data", InvalidFilename: "invalid filename", InvalidInput: "invalid input parameter",
	IsADirectory: "is a directory", NetworkDown: "network down", NetworkUnreachable: "network unreachable",
	NotADirectory: "not a directory", NotConnected: "not connected", NotFound: "entity not found",
	NotSeekable: "seek on unseekable file", Other: "other error", OutOfMemory: "out of memory",
	PermissionDenied: "permission denied", QuotaExceeded: "quota exceeded",
	ReadOnlyFilesystem: "read-only filesystem or storage medium", ResourceBusy: "resource busy",
	StaleNetworkFileHandle: "stale network file handle", StorageFull: "no storage space", TimedOut: "timed out",
	TooManyLinks: "too many links", UnexpectedEof: "unexpected end of file", Unsupported: "unsupported",
	WouldBlock: "operation would block", WriteZero: "write zero", InProgress: "in progress",
	FilesystemLoop: "filesystem loop or indirection limit (e.g. symlink loop)", TooManyOpenFiles: "too many open files",
	InputOutputError: "input/output error", Uncategorized: "uncategorized error",
};

export function isErrorKind(name: string): name is ErrorKind {
	return Object.hasOwn(descriptions, name);
}

declare const Deno: { build: { os: string } } | undefined;
declare const process: { platform: string } | undefined;

/** The platform the program is compiled for, by the name its table of errors has, where the back
 * end says: its errors are numbered and told as that target's C library has them. */
let compiledFor: string | undefined;

/** Numbers and tells the program's errors as glibc does on Linux. */
export function errorsOfLinux(): undefined {
	compiledFor = "linux";
}

/** Numbers and tells the program's errors as Darwin does. */
export function errorsOfDarwin(): undefined {
	compiledFor = "darwin";
}

/** The platform the program is compiled for, or else the one it runs on, by the name its table of
 * errors has; without either, a browser's, the first platform written, as a code there comes only
 * from `from_raw_os_error`. */
export function osPlatform(): string {
	if (compiledFor !== undefined) return compiledFor;
	const platform = typeof Deno !== "undefined" ? Deno.build.os : typeof process !== "undefined" ? process.platform : undefined;
	if (platform !== undefined && Object.hasOwn(OS_ERRORS, platform)) return platform;
	const first = Object.keys(OS_ERRORS)[0];
	if (first === undefined) throw new globalThis.Error("rydshift: no table of the operating system's errors; run `pixi run generate:errors`");
	return first;
}

function osTable(): OsErrorTable {
	const table = OS_ERRORS[osPlatform()];
	if (table === undefined) throw new globalThis.Error("rydshift: no table of the operating system's errors; run `pixi run generate:errors`");
	return table;
}

/** `decode_error_kind` of `code` and the text `strerror_r` gives it, by the platform's table. */
export function osError(code: number): readonly [ErrorKind, string] {
	const table = osTable();
	const entry = table.codes[String(code)];
	if (entry === undefined) return ["Uncategorized", table.unknown.replace("{code}", String(code))];
	const [kindName, message] = entry;
	if (!isErrorKind(kindName)) throw new globalThis.Error(`rydshift: the errors table names the kind ${kindName}, which the runtime has not`);
	return [kindName, message];
}

/** `Error::from_raw_os_error`. */
export function fromRawOsError(code: number): IoError { return new IoError({ tag: "Os", code }); }

/** The code the host's last failing call gave, which `errno` holds in Rust's process: none, 0,
 * until one fails. */
let lastCode = 0;

/** Records `code`, which a call to the host failed with, as `errno` would hold it. */
export function recordOsError(code: number): undefined {
	lastCode = code;
	return undefined;
}

/** `Error::last_os_error`. */
export function lastOsError(): IoError { return fromRawOsError(lastCode); }
/** `raw_os_error`. */
export function rawOsError(error: IoError): Option<number> {
	return error.repr.tag === "Os" ? some(error.repr.code) : null;
}

export function fromKind(kind: ErrorKind): IoError { return new IoError({ tag: "Kind", kind }); }
/** `Error::WRITE_ALL_EOF`, what `write_all` gives where a write takes nothing. */
export function writeAllEof(): IoError {
	return new IoError({ tag: "SimpleMessage", kind: "WriteZero", message: "failed to write whole buffer" });
}
export function newError(kind: ErrorKind, error: Dyn<ErrorVtable>): IoError {
	return new IoError({ tag: "Custom", kind, error });
}
export function other(error: Dyn<ErrorVtable>): IoError { return newError("Other", error); }

/** Drops `error`: the error it was made of, where it was made of one, by its vtable's glue. */
export function dropError(error: IoError): undefined {
	if (error.repr.tag === "Custom") drop(error.repr.error);
}

/** The vtable of the `StringError` that `From<&str> for Box<dyn Error>` makes: the text written
 * by its own `Debug` and `Display`, and no source. */
export const STRING_ERROR: ErrorVtable = {
	...errorRecord(() => null),
	Error: errorRecord(() => null),
	Debug: { fmt: (value, formatter) => (typeof value === "string" ? DebugStr.fmt(value, formatter) : undefined) },
	Display: { fmt: (value, formatter) => (typeof value === "string" ? DisplayStr.fmt(value, formatter) : undefined) },
};

/** `io::Error::new(kind, message)` of a message of the library's own, as text. */
export function textError(kind: ErrorKind, message: string): IoError {
	return newError(kind, { data: message, vtable: STRING_ERROR });
}
export function kind(error: IoError): ErrorKind {
	return error.repr.tag === "Os" ? osError(error.repr.code)[0] : error.repr.kind;
}
export function getRef(error: IoError): Option<Dyn<ErrorVtable>> {
	return error.repr.tag === "Custom" ? some(error.repr.error) : null;
}
/** `get_mut`: the custom error, an object a downcast changes in place. */
export function getMut(error: Ref<IoError>): Option<Dyn<ErrorVtable>> { return getRef(error.v); }
export function intoInner(error: IoError): Option<Dyn<ErrorVtable>> { return getRef(error); }
export function source(error: IoError): Option<Dyn<ErrorVtable>> {
	const repr = error.repr;
	return repr.tag === "Custom" ? repr.error.vtable.Error.source(repr.error.data) : null;
}
/** The deprecated `cause`: the custom error's own, which it may write apart from its source. */
export function cause(error: IoError): Option<Dyn<ErrorVtable>> {
	const repr = error.repr;
	return repr.tag === "Custom" ? repr.error.vtable.Error.cause(repr.error.data) : null;
}

/** Each kind's discriminant: where `ErrorKind` declares it, which its derived comparisons and hash read. */
const DISCRIMINANTS: Readonly<Record<ErrorKind, number>> = {
	NotFound: 0, PermissionDenied: 1, ConnectionRefused: 2, ConnectionReset: 3, HostUnreachable: 4,
	NetworkUnreachable: 5, ConnectionAborted: 6, NotConnected: 7, AddrInUse: 8, AddrNotAvailable: 9,
	NetworkDown: 10, BrokenPipe: 11, AlreadyExists: 12, WouldBlock: 13, NotADirectory: 14, IsADirectory: 15,
	DirectoryNotEmpty: 16, ReadOnlyFilesystem: 17, FilesystemLoop: 18, StaleNetworkFileHandle: 19,
	InvalidInput: 20, InvalidData: 21, TimedOut: 22, WriteZero: 23, StorageFull: 24, NotSeekable: 25,
	QuotaExceeded: 26, FileTooLarge: 27, ResourceBusy: 28, ExecutableFileBusy: 29, Deadlock: 30,
	CrossesDevices: 31, TooManyLinks: 32, InvalidFilename: 33, ArgumentListTooLong: 34, Interrupted: 35,
	Unsupported: 36, UnexpectedEof: 37, OutOfMemory: 38, InProgress: 39, TooManyOpenFiles: 40,
	InputOutputError: 41, Other: 42, Uncategorized: 43,
};

/** Where `ErrorKind` declares `kind`. */
export function discriminant(kind: ErrorKind): number {
	return DISCRIMINANTS[kind];
}

/** `Clone`, and `Copy`: a kind is its name, which nothing changes. */
export const ErrorKindClone: CloneRecord<ErrorKind> = { clone: (value) => value };
/** The derived `PartialEq`: kinds are equal where their names are. */
export const ErrorKindPartialEq = { eq: (left: ErrorKind, right: ErrorKind) => left === right } satisfies PartialEqRecord<ErrorKind>;
export const ErrorKindDebug: DebugRecord<ErrorKind> = { fmt: (value, formatter) => writeStrFormatter(formatter, value) };
export const ErrorKindDisplay: DisplayRecord<ErrorKind> = {
	fmt: (value, formatter) => writeStrFormatter(formatter, descriptions[value]),
};
function cmpErrorKinds(left: ErrorKind, right: ErrorKind): Ordering {
	const difference = DISCRIMINANTS[left] - DISCRIMINANTS[right];
	return difference < 0 ? "Less" : difference > 0 ? "Greater" : "Equal";
}
export const ErrorKindPartialOrd: PartialOrdRecord<ErrorKind> = { partialCmp: cmpErrorKinds };
export const ErrorKindOrd: OrdRecord<ErrorKind> = { cmp: cmpErrorKinds };
/** The derived hash of a fieldless enum writes its discriminant as an `isize`. */
export const ErrorKindHash = {
	hash: (value: ErrorKind, state: Hasher): undefined => writeIsize(state, DISCRIMINANTS[value]),
	primitiveKey: true,
} satisfies HashRecord<ErrorKind> & { primitiveKey: true };
export const Debug: DebugRecord<IoError> = {
	fmt: (value, formatter) => {
		const repr = value.repr;
		if (repr.tag === "Os") {
			const [errorKind, message] = osError(repr.code);
			return finishDebugStruct(
				fieldDebugStruct(
					fieldDebugStruct(
						fieldDebugStruct(debugStruct(formatter, "Os"), "code", repr.code, DebugI32),
						"kind", errorKind, ErrorKindDebug,
					),
					"message", message, DebugStr,
				),
			);
		}
		if (repr.tag === "Kind") {
			return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Kind"), repr.kind, ErrorKindDebug));
		}
		if (repr.tag === "SimpleMessage") {
			return finishDebugStruct(
				fieldDebugStruct(
					fieldDebugStruct(debugStruct(formatter, "Error"), "kind", repr.kind, ErrorKindDebug),
					"message", repr.message, DebugStr,
				),
			);
		}
		return finishDebugStruct(
			fieldDebugStruct(
				fieldDebugStruct(debugStruct(formatter, "Custom"), "kind", repr.kind, ErrorKindDebug),
				"error", repr.error,
			),
		);
	},
};
export const Display: DisplayRecord<IoError> = {
	fmt: (value, formatter) => {
		const repr = value.repr;
		if (repr.tag === "Custom") return repr.error.vtable.Display.fmt(repr.error.data, formatter);
		if (repr.tag === "SimpleMessage") return writeStrFormatter(formatter, repr.message);
		if (repr.tag === "Os") return writeStrFormatter(formatter, `${osError(repr.code)[1]} (os error ${repr.code})`);
		return ErrorKindDisplay.fmt(repr.kind, formatter);
	},
};
export const Error = errorRecord(source, cause);
