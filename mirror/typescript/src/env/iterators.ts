// The iterators of `std::env`: the arguments and the variables, as operating-system text and as
// strings, which `unwrap` each as Rust's do, and the paths a list holds, split as `slice::Split`
// splits it. Each writes its `Debug` as Rust's does: what it has left, or nothing.

import { debugList, debugStruct, debugTuple, entryDebugList, fieldDebugStruct, fieldDebugTuple, finishDebugList, finishDebugStruct, finishDebugTuple, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import type { Formatter, FmtResult } from "../fmt/fmt.ts";
import { render } from "../fmt/text.ts";
import { Iter } from "../iter/iter.ts";
import { FORMATTED, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import { ENV_ARGS_NEXT, ENV_ARGS_NEXT_BACK, ENV_VARS_KEY, ENV_VARS_VALUE } from "../lang/std-locations.ts";
import type { Debug } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { DebugOsStr } from "../path/display.ts";
import { type OsBytes, toOsString } from "../path/os-str.ts";
import type { Result } from "../result/result.ts";

/** A string the program holds, of operating-system text: plain, or with its room. */
export interface StringHolding<T> {
	fromBytes(bytes: OsBytes): Result<T, OsBytes>;
}

/** `into_string().unwrap()` of `bytes`, which panics at `at` where they are not UTF-8. */
function unwrapped<T>(bytes: OsBytes, holding: StringHolding<T>, at: Location): T {
	const text = holding.fromBytes(bytes);
	if (text.ok) return text.value;
	return panic(
		`called \`Result::unwrap()\` on an \`Err\` value: ${render(text.error, DebugOsStr.fmt)}`,
		FORMATTED,
		"report",
		at,
	);
}

/** `env::ArgsOs`: what is left of the arguments, in a vector's iterator. */
export class ArgsOs extends Iter<OsBytes> {
	constructor(public remaining: OsBytes[]) {
		super();
	}

	next(): Option<OsBytes> {
		const next = this.remaining.shift();
		return next === undefined ? null : next;
	}

	override nextBack(): Option<OsBytes> {
		const last = this.remaining.pop();
		return last === undefined ? null : last;
	}

	override sizeHint(): [number, Option<number>] {
		return [this.remaining.length, some(this.remaining.length)];
	}
}

/** `env::Args`: the arguments as strings, each `unwrap`ped. */
export class Args<T> extends Iter<T> {
	constructor(public inner: ArgsOs, readonly holding: StringHolding<T>) {
		super();
	}

	next(): Option<T> {
		const next = this.inner.next();
		return next === null ? null : some(unwrapped(next, this.holding, stdAt(ENV_ARGS_NEXT)));
	}

	override nextBack(): Option<T> {
		const last = this.inner.nextBack();
		return last === null ? null : some(unwrapped(last, this.holding, stdAt(ENV_ARGS_NEXT_BACK)));
	}

	override sizeHint(): [number, Option<number>] {
		return this.inner.sizeHint();
	}
}

/** `env::VarsOs`: what is left of the variables as they were when it was made. */
export class VarsOs extends Iter<[OsBytes, OsBytes]> {
	constructor(public remaining: [OsBytes, OsBytes][]) {
		super();
	}

	next(): Option<[OsBytes, OsBytes]> {
		const next = this.remaining.shift();
		return next === undefined ? null : next;
	}

	override sizeHint(): [number, Option<number>] {
		return [this.remaining.length, some(this.remaining.length)];
	}
}

/** `env::Vars`: the variables as strings, the name `unwrap`ped before the value. */
export class Vars<T> extends Iter<[T, T]> {
	constructor(public inner: VarsOs, readonly holding: StringHolding<T>) {
		super();
	}

	next(): Option<[T, T]> {
		const next = this.inner.next();
		if (next === null) return null;
		const key = unwrapped(next[0], this.holding, stdAt(ENV_VARS_KEY));
		return [key, unwrapped(next[1], this.holding, stdAt(ENV_VARS_VALUE))];
	}

	override sizeHint(): [number, Option<number>] {
		return this.inner.sizeHint();
	}
}

/** The separator of a list of paths, `PATH_SEPARATOR`. */
export const SEPARATOR = 0x3a;

/** `env::SplitPaths`: what is left of the list, or nothing once its last path is given. */
export class SplitPaths extends Iter<OsBytes> {
	constructor(public remaining: OsBytes | null) {
		super();
	}

	next(): Option<OsBytes> {
		const held = this.remaining;
		if (held === null) return null;
		const end = held.indexOf(SEPARATOR);
		if (end < 0) {
			this.remaining = null;
			return toOsString(held);
		}
		this.remaining = held.slice(end + 1);
		return toOsString(held.slice(0, end));
	}

	/** `slice::Split`'s: one more than the bytes left at most, and at least one, until it ends. */
	override sizeHint(): [number, Option<number>] {
		return this.remaining === null ? [0, some(0)] : [1, some(this.remaining.length + 1)];
	}
}

const DebugPair: Debug<[OsBytes, OsBytes]> = {
	fmt: (pair, formatter) =>
		finishDebugTuple(fieldDebugTuple(fieldDebugTuple(debugTuple(formatter, ""), pair[0], DebugOsStr), pair[1], DebugOsStr)),
};

function debugRemaining<T>(formatter: Formatter, name: string, remaining: readonly T[], record: Debug<T>): FmtResult {
	return finishDebugStruct(
		fieldDebugStruct(debugStruct(formatter, name), "inner", remaining, {
			fmt: (items, inner) => finishDebugList(items.reduce((list, item) => entryDebugList(list, item, record), debugList(inner))),
		}),
	);
}

export const DebugArgsOs: Debug<ArgsOs> = { fmt: (args, formatter) => debugRemaining(formatter, "ArgsOs", args.remaining, DebugOsStr) };
export const DebugArgs: Debug<Args<unknown>> = { fmt: (args, formatter) => debugRemaining(formatter, "Args", args.inner.remaining, DebugOsStr) };
export const DebugVarsOs: Debug<VarsOs> = { fmt: (vars, formatter) => debugRemaining(formatter, "VarsOs", vars.remaining, DebugPair) };
export const DebugVars: Debug<Vars<unknown>> = { fmt: (vars, formatter) => debugRemaining(formatter, "Vars", vars.inner.remaining, DebugPair) };
export const DebugSplitPaths: Debug<SplitPaths> = {
	fmt: (_paths, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "SplitPaths")),
};
