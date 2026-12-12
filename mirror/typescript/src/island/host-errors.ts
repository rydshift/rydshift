// The errors of the program that an island holds: the payload of an `io::Error` it was handed or
// lent, and the source or cause of one, each by a handle into a table of its instance. The island
// formats one, asks for its source, its description and its cause, and lets go of it through the
// functions of the module `rydshift` it imports, saying as it lets go whether it owned it. Its standard library reads an error of the
// operating system as the host's through three more: the host's number for WASI's, and the kind
// and text of the host's, as the program reads them. It asks through one more whether the program
// holds a payload of a type of its crate as its value, which it then gives it as one. Those never
// throw: what the program throws while formatting is kept for the island's caller, and the island
// is told formatting failed.

import { failed, type FormatSpec, Formatter, StringSink } from "../fmt/fmt.ts";
import { discriminant, osError, osPlatform } from "../io/error.ts";
import { abort, writeStderr } from "../io/io.ts";
import { drop, type Dyn, type ErrorVtable } from "../lang/dyn.ts";
import { char } from "./codec.ts";
import { buffer, bytes, place } from "./memory.ts";
import { errorCopy } from "./registered.ts";
import { WASI_ERRNOS } from "./wasi-errnos.ts";
import { Reader, readU16, readU8 } from "./wire.ts";

/** The module an island imports these functions from. */
export const ERROR_MODULE = "rydshift";

const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/** What the island is told of a formatting that failed, in place of the length of its text. */
const FORMAT_FAILED = -1n;

/** The errors one instance of an island holds, by their handles, which start at 1: 0 is none. */
export class HostErrors {
	readonly lent = new Map<bigint, Dyn<ErrorVtable>>();
	next = 1n;
	/** The text of the last error formatted, until the island asks for it. */
	text: Uint8Array = new Uint8Array();
}

/** Hands `error` to the island, which says whether it owned it as it lets go, and gives its handle. */
export function lend(errors: HostErrors, error: Dyn<ErrorVtable>): bigint {
	const handle = errors.next;
	errors.next += 1n;
	errors.lent.set(handle, error);
	return handle;
}

/** The error at `handle`, which the island holds, and which it may give back a reference to. */
export function held(errors: HostErrors, handle: bigint): Dyn<ErrorVtable> {
	const error = errors.lent.get(handle);
	if (error === undefined) throw new Error(`the island holds no error of the program's by the handle ${handle}`);
	return error;
}

/** The error the island gives back by its handle, which it holds no longer. */
export function takeBack(errors: HostErrors, handle: bigint): Dyn<ErrorVtable> {
	const error = held(errors, handle);
	errors.lent.delete(handle);
	return error;
}

const ALIGNMENTS = [null, "left", "right", "center"] as const;
const SIGNS = [null, "+", "-"] as const;
const HEXES = [null, "lower", "upper"] as const;

function named<Option>(reader: Reader, options: readonly Option[]): Option {
	const byte = readU8(reader);
	const option = options[byte];
	if (option === undefined) throw new Error(`the island named no option of a formatter by ${byte}`);
	return option;
}

function count(reader: Reader): number | null {
	return readU8(reader) === 0 ? null : readU16(reader);
}

/** The options of a formatter of the island's, as it writes them: as the host writes its own. */
export function readSpec(reader: Reader): FormatSpec {
	return {
		fill: char.decode(reader),
		align: named(reader, ALIGNMENTS),
		sign: named(reader, SIGNS),
		alternate: readU8(reader) === 1,
		zeroPad: readU8(reader) === 1,
		width: count(reader),
		precision: count(reader),
		debugHex: named(reader, HEXES),
	};
}

const encoder = new TextEncoder();

/**
 * The functions an island imports from `rydshift`, over the memory `memory` returns. What the
 * program throws is handed to `fail`, and kept for the island's caller. A thread the island
 * spawned runs in a worker of its own, where no error of the program's is: one that formats, or
 * lets go of, an error of the program's aborts, saying why.
 */
export function errorImports(
	errors: HostErrors,
	memory: () => WebAssembly.Memory,
	spawned: boolean,
	fail: (cause: unknown) => undefined,
): WebAssembly.ModuleImports {
	/** Runs `body`, giving what it gives, or `otherwise` where it threw. */
	const computing = <Answer>(otherwise: Answer, body: () => Answer): Answer => {
		try {
			return body();
		} catch (error) {
			fail(error);
			return otherwise;
		}
	};
	/** Runs `body`, which reaches an error of the program's, as `computing` does. */
	const answering = <Answer>(otherwise: Answer, body: () => Answer): Answer => computing(otherwise, () => {
		if (spawned) {
			writeStderr("rydshift: an error of the program's that the island holds is reached only from the program's thread, and a thread the island spawned reached one, so it aborts\n");
			abort();
		}
		return body();
	});
	return {
		/** The host's number of WASI's error `wasi`, which an island's `errno` holds: 0 is none. */
		os_code: (wasi: number): number => computing(wasi, () => {
			if (wasi === 0) return 0;
			const code = WASI_ERRNOS[osPlatform()]?.[wasi];
			if (code === undefined) throw new Error(`the island failed with WASI's error ${wasi}, which ${osPlatform()} has no number for`);
			return code;
		}),
		/** WASI's number of the host's error `code`, or 0 where WASI has none. */
		os_errno: (code: number): number => computing(0, () => {
			for (const [wasi, hosts] of Object.entries(WASI_ERRNOS[osPlatform()] ?? {})) if (hosts === code) return Number(wasi);
			return 0;
		}),
		/** Where `ErrorKind` declares the kind of the host's error `code`. */
		os_kind: (code: number): number => computing(discriminant("Uncategorized"), () => discriminant(osError(code)[0])),
		/**
		 * Writes as much of the text of the host's error `code` as fits `capacity` bytes at `into`,
		 * and gives its whole length, which the island asks again for where it did not fit.
		 */
		os_text: (code: number, into: bigint, capacity: bigint): bigint => computing(0n, () => {
			const text = encoder.encode(osError(code)[1]);
			const written = Math.min(text.length, place(capacity));
			const at = place(into);
			new Uint8Array(buffer(memory(), at + written), at, written).set(text.subarray(0, written));
			return BigInt(text.length);
		}),
		/** Formats the error at `handle` by the island's options, and gives the length of the text. */
		error_format: (handle: bigint, debug: number, spec: bigint, length: bigint): bigint => answering(FORMAT_FAILED, () => {
			const options = readSpec(new Reader(bytes(memory(), place(spec), place(length)).slice()));
			const error = held(errors, handle);
			const sink = new StringSink();
			const formatter = new Formatter(options, sink);
			const record = debug === 1 ? error.vtable.Debug : error.vtable.Display;
			if (failed(record.fmt(error.data, formatter))) return FORMAT_FAILED;
			errors.text = encoder.encode(sink.text);
			return BigInt(errors.text.length);
		}),
		/** The deprecated description of the error at `handle`, as `error_format` gives its text. */
		error_description: (handle: bigint): bigint => answering(FORMAT_FAILED, () => {
			const error = held(errors, handle);
			errors.text = encoder.encode(error.vtable.Error.description(error.data));
			return BigInt(errors.text.length);
		}),
		/** Writes the text of the last error formatted or described at `into`, where the island made room for it. */
		error_text: (into: bigint): undefined => answering(undefined, () => {
			const at = place(into);
			new Uint8Array(buffer(memory(), at + errors.text.length), at, errors.text.length).set(errors.text);
			errors.text = new Uint8Array();
			return undefined;
		}),
		/** The handle of the source of the error at `handle`, which it lends, or 0 for none. */
		error_source: (handle: bigint): bigint => answering(0n, () => {
			const error = held(errors, handle);
			const source = error.vtable.Error.source(error.data);
			return source === null ? 0n : lend(errors, source);
		}),
		/** The handle of the deprecated cause of the error at `handle`, which it lends, or 0 for none. */
		error_cause: (handle: bigint): bigint => answering(0n, () => {
			const error = held(errors, handle);
			const cause = error.vtable.Error.cause(error.data);
			return cause === null ? 0n : lend(errors, cause);
		}),
		/** Whether the program holds a payload of the type `identity` names as its value, which the island then gives it as one. */
		payload_known: (identity: bigint, length: bigint): number => answering(0, () => {
			const named = decoder.decode(bytes(memory(), place(identity), place(length)));
			return errorCopy(named) === undefined ? 0 : 1;
		}),
		/** Lets go of the error at `handle`, which drops where the island owned it. */
		error_release: (handle: bigint, owned: number): undefined => answering(undefined, () => {
			const error = takeBack(errors, handle);
			if (owned === 1) drop(error);
			return undefined;
		}),
	};
}
