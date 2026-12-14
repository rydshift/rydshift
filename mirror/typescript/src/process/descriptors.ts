// The worker that holds the pipes of the children the program starts, started with the first of
// them: the host moves a pipe's bytes only as its event loop turns, which the program's thread
// never lets it. The program asks it and waits, as it would in the system's calls.

import { hostError } from "../env/host.ts";
import type { IoError } from "../io/error.ts";
import { type Answered, programClient, type SystemClient } from "../island/system/client.ts";
import { type Call, Errno, errnoName } from "../island/system/protocol.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";

interface SystemErrors {
	constants: { errno: Readonly<Record<string, number>> };
}

declare const process: { getBuiltinModule?(name: "node:os"): SystemErrors } | undefined;

let held: SystemClient | undefined;

/** The worker, or none in a browser, which runs no child. */
export function descriptors(): SystemClient | undefined {
	held ??= programClient();
	return held;
}

/** The host's number of the error it names `name`. */
export function errorNumber(name: string): number | undefined {
	return typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:os").constants.errno[name];
}

/** The `io::Error` of the worker's error `errno`, which it numbers as WASI does. */
function systemError(errno: number): IoError {
	const number = errorNumber(errnoName(errno) ?? "");
	if (number === undefined) throw new Error(`the host names no error of the worker's number ${errno}`);
	return hostError({ errno: number });
}

/** What `client` answers `call` with, as an `io::Result`. */
export function asked(client: SystemClient, call: Call, room = 0): Result<Answered, IoError> {
	const answer = client.call(call, room);
	return answer.errno === Errno.SUCCESS ? ok(answer) : err(systemError(answer.errno));
}
