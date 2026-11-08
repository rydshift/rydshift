// `format_args!`: the pieces of a template, the arguments its placeholders write, and the
// options each placeholder asks of its argument.
import { LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import type { Formatter, FormatSpec } from "./fmt.ts";
import { writeFmt } from "./fmt.ts";
import type { Clone, Debug, Display } from "../lang/traits.ts";

export type Argument = RenderArgument | CountArgument;

export interface RenderArgument {
	readonly kind: "render";
	readonly render: (formatter: Formatter) => unknown;
	readonly spec: FormatSpec | null;
}

export interface CountArgument {
	readonly kind: "count";
	readonly count: number;
}

export interface PlaceholderSpec extends Omit<FormatSpec, "width" | "precision"> {
	readonly arg: number;
	readonly width: number | { readonly arg: number } | null;
	readonly precision: number | { readonly arg: number } | null;
}

export type Arguments = { readonly pieces: readonly string[]; readonly args: readonly Argument[] };

function resolvedCount(value: number | { readonly arg: number } | null, args: readonly Argument[]): number | null {
	if (value === null || typeof value === "number") return value;
	const argument = args[value.arg];
	if (argument === undefined) return panic("format argument index out of range");
	return argument.kind === "count"
		? argument.count
		: panic("format count argument was not created with count()");
}

export function arg<T>(value: T, formatterFunction: (value: T, formatter: Formatter) => unknown, spec: FormatSpec | null = null): Argument {
	return { kind: "render", render: (formatter) => formatterFunction(value, formatter), spec };
}

/** `Argument::from_usize`: a width or a precision, which must fit a `u16`. */
export function count(value: number, at?: Location): Argument {
	if (value > 0xffff) panic("Formatting argument out of range", LITERAL, "report", at);
	return { kind: "count", count: value };
}

function isDefaultPlaceholder(placeholder: PlaceholderSpec, index: number): boolean {
	return placeholder.arg === index && placeholder.fill === " " && placeholder.align === null &&
		placeholder.sign === null && !placeholder.alternate && !placeholder.zeroPad &&
		placeholder.width === null && placeholder.precision === null && placeholder.debugHex === null;
}

function composeArguments(args: readonly Argument[], placeholders: readonly PlaceholderSpec[]): Argument[] {
	const composed: Argument[] = [];
	for (const placeholder of placeholders) {
		const source = args[placeholder.arg];
		if (source === undefined) panic("format argument index out of range");
		if (source.kind !== "render") panic("format placeholder refers to a count argument");
		const spec: FormatSpec = {
			fill: placeholder.fill, align: placeholder.align, sign: placeholder.sign,
			alternate: placeholder.alternate, zeroPad: placeholder.zeroPad,
			width: resolvedCount(placeholder.width, args), precision: resolvedCount(placeholder.precision, args),
			debugHex: placeholder.debugHex,
		};
		composed.push({ kind: "render", render: source.render, spec });
	}
	return composed;
}

export function compose(pieces: readonly string[], args: readonly Argument[], placeholders: readonly PlaceholderSpec[]): Arguments {
	if (placeholders.length === 0) return { pieces, args: [] };
	if (args.length === placeholders.length) {
		let useArgumentsDirectly = true;
		for (let index = 0; index < placeholders.length; index += 1) {
			const placeholder = placeholders[index];
			if (placeholder === undefined) { useArgumentsDirectly = false; break; }
			const source = args[placeholder.arg];
			if (source === undefined) panic("format argument index out of range");
			if (source.kind !== "render") panic("format placeholder refers to a count argument");
			if (!isDefaultPlaceholder(placeholder, index) || source.spec !== null) {
				useArgumentsDirectly = false;
				break;
			}
		}
		if (useArgumentsDirectly) return { pieces, args };
	}
	return { pieces, args: composeArguments(args, placeholders) };
}

export function asStr(argumentsValue: Arguments): string | null { return argumentsValue.args.length === 0 && argumentsValue.pieces.length === 1 ? argumentsValue.pieces[0] ?? "" : null; }

export const CloneArguments: Clone<Arguments> = { clone: (value) => value };
export const CopyArguments = CloneArguments;
export const DebugArguments: Debug<Arguments> = { fmt: (value, formatter) => writeFmt(formatter, value) };
export const DisplayArguments: Display<Arguments> = { fmt: (value, formatter) => writeFmt(formatter, value) };
