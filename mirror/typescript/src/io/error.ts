import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import type { Dyn, ErrorVtable } from "../lang/index.ts";
import type { Debug as DebugRecord, Display as DisplayRecord } from "../lang/traits.ts";
import { some } from "../option/option.ts";
import { DebugStr } from "../str/records.ts";
import type { Option } from "../option/index.ts";

export type ErrorKind =
	| "NotFound" | "PermissionDenied" | "ConnectionRefused" | "ConnectionReset"
	| "HostUnreachable" | "NetworkUnreachable" | "ConnectionAborted" | "NotConnected"
	| "AddrInUse" | "AddrNotAvailable" | "NetworkDown" | "BrokenPipe" | "AlreadyExists"
	| "WouldBlock" | "NotADirectory" | "IsADirectory" | "DirectoryNotEmpty"
	| "ReadOnlyFilesystem" | "StaleNetworkFileHandle" | "InvalidInput" | "InvalidData"
	| "TimedOut" | "WriteZero" | "StorageFull" | "NotSeekable" | "QuotaExceeded"
	| "FileTooLarge" | "ResourceBusy" | "ExecutableFileBusy" | "Deadlock" | "CrossesDevices"
	| "TooManyLinks" | "InvalidFilename" | "ArgumentListTooLong" | "Interrupted"
	| "Unsupported" | "UnexpectedEof" | "OutOfMemory" | "Other";

type Repr =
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
	WouldBlock: "operation would block", WriteZero: "write zero",
};

export function fromKind(kind: ErrorKind): IoError { return new IoError({ tag: "Kind", kind }); }
/** `Error::WRITE_ALL_EOF`, what `write_all` gives where a write takes nothing. */
export function writeAllEof(): IoError {
	return new IoError({ tag: "SimpleMessage", kind: "WriteZero", message: "failed to write whole buffer" });
}
export function newError(kind: ErrorKind, error: Dyn<ErrorVtable>): IoError {
	return new IoError({ tag: "Custom", kind, error });
}
export function other(error: Dyn<ErrorVtable>): IoError { return newError("Other", error); }
export function kind(error: IoError): ErrorKind { return error.repr.kind; }
export function getRef(error: IoError): Option<Dyn<ErrorVtable>> {
	return error.repr.tag === "Custom" ? some(error.repr.error) : null;
}
export function intoInner(error: IoError): Option<Dyn<ErrorVtable>> { return getRef(error); }
export function source(error: IoError): Option<Dyn<ErrorVtable>> {
	const repr = error.repr;
	return repr.tag === "Custom" ? repr.error.vtable.Error.source(repr.error.data) : null;
}

export const ErrorKindDebug: DebugRecord<ErrorKind> = { fmt: (value, formatter) => writeStrFormatter(formatter, value) };
export const ErrorKindDisplay: DisplayRecord<ErrorKind> = {
	fmt: (value, formatter) => writeStrFormatter(formatter, descriptions[value]),
};
export const Debug: DebugRecord<IoError> = {
	fmt: (value, formatter) => {
		const repr = value.repr;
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
		return ErrorKindDisplay.fmt(repr.kind, formatter);
	},
};
export const Error = { source };
