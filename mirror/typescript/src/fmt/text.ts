// What a formatting call gives as text: `format!`, `to_string`, `write!` into a string, and a
// panic's message, each failing as Rust's does when an implementation fails on its own.

import { FORMATTED, LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import { STRING_DISPLAY, STRING_FORMAT } from "../lang/std-locations.ts";
import type { Ref } from "../lang/ref.ts";
import type { Debug } from "../lang/traits.ts";
import { failed, FmtError, type FmtResult, Formatter, OK_UNIT, toString, writeFmt } from "./fmt.ts";
import type { Arguments } from "./arguments.ts";

/** What `format!` and printing panic with when an implementation fails on its own. */
export const STREAM_DID_NOT = "a formatting trait implementation returned an error when the underlying stream did not";

/**
 * The text of `argumentsValue`, and whether an implementation failed on its own part way,
 * which a string never makes it do.
 */
export function written(argumentsValue: Arguments): { readonly text: string; readonly failed: boolean } {
	const formatter = new Formatter();
	const result = writeFmt(formatter, argumentsValue);
	return { text: toString(formatter), failed: !result.ok };
}

/**
 * `write!` into a string: what was written is kept, and an implementation that fails on its
 * own gives its error, as `String`'s `write_fmt` does.
 */
export function writeString(target: Ref<string>, argumentsValue: Arguments): FmtResult {
	const { text, failed: failing } = written(argumentsValue);
	target.v += text;
	return failing ? { ok: false, error: new FmtError() } : OK_UNIT;
}

/**
 * The arguments of a template already made (`formatting = "template"`): they write `text`,
 * and nothing is formatted when they are written.
 */
export function text(made: string): Arguments {
	return { pieces: [made], args: [] };
}

/**
 * A value of a template, written by its `Display` where the template is made. One that fails
 * on its own panics there, as `format!` panics.
 */
export function shown<T>(value: T, formatterFunction: (value: T, formatter: Formatter) => unknown): string {
	const formatter = new Formatter();
	if (failed(formatterFunction(value, formatter))) panic(`${STREAM_DID_NOT}: Error`, FORMATTED, "report", stdAt(STRING_FORMAT));
	return toString(formatter);
}

/** `format!`, which panics where an implementation fails on its own. */
export function format(argumentsValue: Arguments): string {
	const { text, failed: failing } = written(argumentsValue);
	return failing ? panic(`${STREAM_DID_NOT}: Error`, FORMATTED, "report", stdAt(STRING_FORMAT)) : text;
}

/**
 * `panic!` of a template: its payload is a `&'static str` where the template formats nothing, as
 * `Arguments::as_str` gives one, and a `String` otherwise.
 */
export function panicArguments(argumentsValue: Arguments, location?: Location): never {
	const literal = argumentsValue.args.length === 0 && argumentsValue.pieces.length <= 1;
	return panic(format(argumentsValue), literal ? LITERAL : FORMATTED, "report", location);
}

/** `to_string` of a value by its `Display`, which panics where the implementation fails. */
export function display<T>(value: T, formatterFunction: (value: T, formatter: Formatter) => unknown): string {
	const formatter = new Formatter();
	if (failed(formatterFunction(value, formatter))) panic("a Display implementation returned an error unexpectedly: Error", FORMATTED, "report", stdAt(STRING_DISPLAY));
	return toString(formatter);
}

/** What a value's formatting writes, failing or not, as a panic's message shows it. */
export function render<T>(value: T, formatterFunction: (value: T, formatter: Formatter) => unknown): string {
	const formatter = new Formatter();
	formatterFunction(value, formatter);
	return toString(formatter);
}

export function assertFailed<L, R>(
	kind: "Eq" | "Ne" | "Match",
	left: L,
	right: R,
	message: Arguments | null,
	leftDebug: Debug<L>,
	rightDebug: Debug<R>,
	location?: Location,
): never {
	const operator = kind === "Eq" ? "==" : kind === "Ne" ? "!=" : "matches";
	const detail = message === null ? "" : `: ${format(message)}`;
	return panic(`assertion \`left ${operator} right\` failed${detail}\n  left: ${render(left, leftDebug.fmt)}\n right: ${render(right, rightDebug.fmt)}`, FORMATTED, "report", location);
}
