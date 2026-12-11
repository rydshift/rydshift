// `process::ExitStatus` as Rust's Unix library holds it: the wait status `waitpid` gives, read by
// the macros of the system the program runs on, and shown as Rust shows it.

import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import { type Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import type { Clone, Debug, Default, Display, PartialEq } from "../lang/traits.ts";
import { Debug as DebugI32 } from "../num/integer/namespaces/i32.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { HOST_OS } from "../fs/host.ts";

/** `process::ExitStatus`, held as the `c_int` wait status. */
export type ExitStatus = number;

const DARWIN = HOST_OS === "darwin";
/** The low seven bits of a stopped child's status, which Apple's systems also give a continued
 * one, whose stop signal is then 0x13. */
const STOPPED = 0x7f;
const DARWIN_CONTINUED = 0x13;

/** `WTERMSIG`. */
const low = (status: ExitStatus): number => status & 0x7f;
/** `WEXITSTATUS`. */
const high = (status: ExitStatus): number => (status >> 8) & 0xff;
/** `WSTOPSIG`, which Apple's systems do not mask. */
const stopSignal = (status: ExitStatus): number => (DARWIN ? status >> 8 : high(status));

function exited(status: ExitStatus): boolean {
	return low(status) === 0;
}

function signaled(status: ExitStatus): boolean {
	return low(status) !== 0 && low(status) !== STOPPED;
}

function stopped(status: ExitStatus): boolean {
	if (DARWIN) return low(status) === STOPPED && stopSignal(status) !== DARWIN_CONTINUED;
	return (status & 0xff) === STOPPED;
}

function continued(status: ExitStatus): boolean {
	if (DARWIN) return low(status) === STOPPED && stopSignal(status) === DARWIN_CONTINUED;
	return status === 0xffff;
}

export function exitStatusSuccess(status: ExitStatus): boolean {
	return status === 0;
}

export function exitStatusCode(status: ExitStatus): Option<number> {
	return exited(status) ? some(high(status)) : null;
}

export function exitStatusSignal(status: ExitStatus): Option<number> {
	return signaled(status) ? some(low(status)) : null;
}

export function exitStatusCoreDumped(status: ExitStatus): boolean {
	return signaled(status) && (status & 0x80) !== 0;
}

export function exitStatusStoppedSignal(status: ExitStatus): Option<number> {
	return stopped(status) ? some(stopSignal(status)) : null;
}

export function exitStatusContinued(status: ExitStatus): boolean {
	return continued(status);
}

export function exitStatusIntoRaw(status: ExitStatus): number {
	return status;
}

export function exitStatusFromRaw(raw: number): ExitStatus {
	return raw;
}

/** Each signal Rust's `signal_string` names on Linux, by its number there. */
const LINUX_SIGNALS: readonly (readonly [number, string])[] = [
	[1, "SIGHUP"], [2, "SIGINT"], [3, "SIGQUIT"], [4, "SIGILL"], [5, "SIGTRAP"], [6, "SIGABRT"],
	[7, "SIGBUS"], [8, "SIGFPE"], [9, "SIGKILL"], [10, "SIGUSR1"], [11, "SIGSEGV"], [12, "SIGUSR2"],
	[13, "SIGPIPE"], [14, "SIGALRM"], [15, "SIGTERM"], [16, "SIGSTKFLT"], [17, "SIGCHLD"],
	[18, "SIGCONT"], [19, "SIGSTOP"], [20, "SIGTSTP"], [21, "SIGTTIN"], [22, "SIGTTOU"],
	[23, "SIGURG"], [24, "SIGXCPU"], [25, "SIGXFSZ"], [26, "SIGVTALRM"], [27, "SIGPROF"],
	[28, "SIGWINCH"], [29, "SIGIO"], [30, "SIGPWR"], [31, "SIGSYS"],
];

/** Each signal Rust's `signal_string` names on Apple's systems, by its number there. */
const DARWIN_SIGNALS: readonly (readonly [number, string])[] = [
	[1, "SIGHUP"], [2, "SIGINT"], [3, "SIGQUIT"], [4, "SIGILL"], [5, "SIGTRAP"], [6, "SIGABRT"],
	[7, "SIGEMT"], [8, "SIGFPE"], [9, "SIGKILL"], [10, "SIGBUS"], [11, "SIGSEGV"], [12, "SIGSYS"],
	[13, "SIGPIPE"], [14, "SIGALRM"], [15, "SIGTERM"], [16, "SIGURG"], [17, "SIGSTOP"],
	[18, "SIGTSTP"], [19, "SIGCONT"], [20, "SIGCHLD"], [21, "SIGTTIN"], [22, "SIGTTOU"],
	[23, "SIGIO"], [24, "SIGXCPU"], [25, "SIGXFSZ"], [26, "SIGVTALRM"], [27, "SIGPROF"],
	[28, "SIGWINCH"], [29, "SIGINFO"], [30, "SIGUSR1"], [31, "SIGUSR2"],
];

/** The signals of the system the program runs on, by number and by name. */
export const SIGNALS: readonly (readonly [number, string])[] = DARWIN ? DARWIN_SIGNALS : LINUX_SIGNALS;

/** Names the host gives a signal beside the one Rust's table names it by. */
const ALIASES: Readonly<Record<string, string>> = { SIGIOT: "SIGABRT", SIGPOLL: "SIGIO", SIGUNUSED: "SIGSYS" };

/** The wait status of a child that exited with `code`, or that the signal named ended. */
export function waitStatus(code: number | null, signal: string | null): ExitStatus {
	if (signal !== null) {
		const name = ALIASES[signal] ?? signal;
		return SIGNALS.find(([, named]) => named === name)?.[0] ?? 0;
	}
	return ((code ?? 0) & 0xff) << 8;
}

/** Whether the system the program runs on lays out a wait status as Apple's systems do. */
export const APPLE_WAIT_STATUS = DARWIN;

/** `signal_string`: the name after a signal's number, or nothing for one it does not know. */
function signalString(signal: number): string {
	const named = SIGNALS.find(([number]) => number === signal);
	return named === undefined ? "" : ` (${named[1]})`;
}

/** The status as `ExitStatus`'s `Display` writes it, which `write!` does with no padding. */
function shown(status: ExitStatus): string {
	if (exited(status)) return `exit status: ${high(status)}`;
	if (signaled(status)) {
		const signal = low(status);
		const dumped = (status & 0x80) !== 0 ? " (core dumped)" : "";
		return `signal: ${signal}${signalString(signal)}${dumped}`;
	}
	if (stopped(status)) {
		const signal = stopSignal(status);
		return `stopped (not terminated) by signal: ${signal}${signalString(signal)}`;
	}
	if (continued(status)) return "continued (WIFCONTINUED)";
	return `unrecognised wait status: ${status} 0x${(status >>> 0).toString(16)}`;
}

export const DisplayExitStatus: Display<ExitStatus> = {
	fmt: (status, formatter: Formatter) => writeStrFormatter(formatter, shown(status)),
};

/** `ExitStatus(unix_wait_status(N))`, as the struct and the platform's derive it. */
const DebugWaitStatus: Debug<ExitStatus> = {
	fmt: (status, formatter) =>
		finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "unix_wait_status"), status, DebugI32)),
};

export const DebugExitStatus: Debug<ExitStatus> = {
	fmt: (status, formatter) =>
		finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "ExitStatus"), status, DebugWaitStatus)),
};

export const PartialEqExitStatus: PartialEq<ExitStatus> = { isEq: true, eq: (left, right) => left === right };

export const CloneExitStatus: Clone<ExitStatus> = { clone: (status) => status };

/** `ExitStatus::default()`, a child that exited with 0. */
export const DefaultExitStatus: Default<ExitStatus> = { default: () => 0 };
