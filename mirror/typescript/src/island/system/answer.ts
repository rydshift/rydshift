// What the worker of an island's descriptors answers a call with, and the host's failures as
// WASI numbers them.

import { errorCode } from "./node.ts";
import { Errno, errnoNamed } from "./protocol.ts";

/** An answer: WASI's error number, and on success the numbers and bytes the call gives. */
export interface Answer {
	readonly errno: number;
	readonly numbers?: readonly bigint[];
	readonly bytes?: Uint8Array;
}

export const SUCCESS: Answer = { errno: Errno.SUCCESS };

/** A success that gives `numbers`, and `bytes` where there are any. */
export function gives(numbers: readonly bigint[], bytes?: Uint8Array): Answer {
	return bytes === undefined ? { errno: Errno.SUCCESS, numbers } : { errno: Errno.SUCCESS, numbers, bytes };
}

export function refused(errno: number): Answer {
	return { errno };
}

/**
 * WASI's number of the host's failure `error`. What is not a failure of the system, which no
 * number names, is the host's own, and is thrown on to the thread that asked.
 */
export function errnoOf(error: unknown): number {
	const code = errorCode(error);
	const errno = code === undefined ? undefined : errnoNamed(code);
	if (errno === undefined) throw error;
	return errno;
}

/** `call`'s answer, or the host's failure as WASI numbers it. */
export function hosted(call: () => Answer): Answer {
	try {
		return call();
	} catch (error) {
		return refused(errnoOf(error));
	}
}
