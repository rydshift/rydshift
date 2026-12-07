// `std::panic`'s `catch_unwind`, `resume_unwind` and `panic_any`: a panic's payload as Rust's
// `Box<dyn Any + Send>` holds it, the `&'static str` or `String` of its message or the value it
// was handed, told apart by the identities rustc gives those types.
import type { Formatter } from "../fmt/fmt.ts";
import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import type { Result } from "../result/result.ts";
import { COPY_KEY, DROP_GLUE } from "./dyn.ts";
import type { PLACED } from "./dyn-places.ts";
import { calledOnce } from "./called-once.ts";
import type { Location } from "./location.ts";
import { panic, type PanicHookInfo, type PanicPayload, RustPanic } from "./panic.ts";
import type { Option } from "../option/option.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { some } from "../option/option.ts";
import { RustString } from "../string/rust-string.ts";
import type { Debug, Default } from "./traits.ts";

/** rustc's identities of `&'static str` and `String`, a panic's message payloads, and their
 * layouts on the target, which a payload of text keeps. */
export interface PayloadIdentities {
	readonly literal: string;
	readonly formatted: string;
	readonly literalLayout: SortLayout;
	readonly formattedLayout: SortLayout;
}

/** A `Box<dyn Any + Send>`: the value, and the identity of its type with the glue that drops it. */
export interface PayloadObject {
	readonly layout?: SortLayout | undefined;
	readonly data: unknown;
	readonly vtable: { readonly typeId: string; readonly Any: { readonly typeId: string }; readonly [DROP_GLUE]?: ((data: never) => unknown) | undefined; readonly [COPY_KEY]?: string; readonly [PLACED]?: boolean };
}

function object(data: unknown, typeId: string, layout?: SortLayout, drop?: (data: never) => unknown): PayloadObject {
	const vtable = drop === undefined
		? { typeId, Any: { typeId } }
		: { typeId, Any: { typeId }, [DROP_GLUE]: drop };
	return { data, layout, vtable };
}

/** The payload of a panic of `message` as Rust's `Box<dyn Any + Send>` holds it. */
function payloadOf(message: string, payload: PanicPayload, identities: PayloadIdentities): PayloadObject {
	switch (payload.kind) {
		case "literal":
			return object(message, identities.literal, identities.literalLayout);
		case "formatted":
			return object(message, identities.formatted, identities.formattedLayout);
		case "value":
			return payload.object;
	}
}

/** `PanicHookInfo::payload`: the payload of the panic the hook was handed. */
export function hookPayload(info: PanicHookInfo, identities: PayloadIdentities): PayloadObject {
	return payloadOf(info.message, info.payload, identities);
}

/** `PanicHookInfo::payload_as_str`: the payload, where it is a `&'static str` or a `String`. */
export function hookPayloadAsStr(info: PanicHookInfo, identities: PayloadIdentities): Option<string> {
	const text = payloadText(hookPayload(info, identities), identities);
	return text === null ? null : some(text);
}

/** `PanicHookInfo::location`: where the panic began. */
export function hookLocation(info: PanicHookInfo): Option<Location> {
	return info.location === undefined ? null : some(info.location);
}

/**
 * `catch_unwind`: what `call` gives, or the payload of a panic that unwinds out of it, what the
 * closure owns dropped as its call ends.
 */
export function catchUnwind<R>(call: () => R, identities: PayloadIdentities): Result<R, PayloadObject> {
	try {
		return { ok: true, value: calledOnce(call) };
	} catch (thrown) {
		if (!(thrown instanceof RustPanic)) throw thrown;
		return { ok: false, error: payloadOf(thrown.message, thrown.payload, identities) };
	}
}

/**
 * The message a panic of `payload` is reported with: the text it holds, where it is a `&'static
 * str` or a `String`, and `Box<dyn Any>` otherwise.
 */
/** The text a payload is, where it is a `&'static str` or a `String`, held as text or as an object. */
function payloadText({ data, vtable }: PayloadObject, identities: PayloadIdentities): string | null {
	if (vtable.typeId !== identities.literal && vtable.typeId !== identities.formatted) return null;
	if (typeof data === "string") return data;
	return data instanceof RustString ? data.text : null;
}

function messageOf(payload: PayloadObject, identities: PayloadIdentities): string {
	return payloadText(payload, identities) ?? "Box<dyn Any>";
}

/** `resume_unwind`: a panic of `payload`, which the hook does not report again. */
export function resumeUnwind(payload: PayloadObject, identities: PayloadIdentities): never {
	return panic(messageOf(payload, identities), { kind: "value", object: payload }, "silent");
}

/**
 * `panic_any`: a panic of `value`, of the type `typeId` names, which `drop` drops where it has
 * glue, reported as the hook reports its payload.
 */
export function panicAny(
	value: unknown, typeId: string, identities: PayloadIdentities, location: Location, layout: SortLayout, drop?: (data: never) => unknown,
): never {
	const payload = object(value, typeId, layout, drop);
	return panic(messageOf(payload, identities), { kind: "value", object: payload }, "report", location);
}

/** `AssertUnwindSafe`, which holds its value at `0` and dereferences to it. */
export class AssertUnwindSafe<T> {
	0: T;
	constructor(value: T) {
		this[0] = value;
	}
}

export function newAssertUnwindSafe<T>(value: T): AssertUnwindSafe<T> {
	return new AssertUnwindSafe(value);
}

export function DebugAssertUnwindSafe<T>(inner: Debug<T>): Debug<AssertUnwindSafe<T>> {
	return {
		fmt: (value, formatter: Formatter) => {
			const builder = debugTuple(formatter, "AssertUnwindSafe");
			fieldDebugTuple(builder, value[0], inner);
			finishDebugTuple(builder);
		},
	};
}

export function DefaultAssertUnwindSafe<T>(inner: Default<T>): Default<AssertUnwindSafe<T>> {
	return { default: () => new AssertUnwindSafe(inner.default()) };
}
