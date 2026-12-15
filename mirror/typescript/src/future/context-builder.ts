// `std::task::ContextBuilder`, and what a context gives of what it was built with.
import {
	debugStruct,
	debugTuple,
	fieldDebugStruct,
	fieldDebugTuple,
	finishDebugStruct,
	finishDebugTuple,
	finishNonExhaustiveDebugStruct,
} from "../fmt/builders.ts";
import { type FmtResult, type Formatter, pad, writeStr } from "../fmt/fmt.ts";
import type { Debug } from "../lang/traits.ts";
import { Context, type ContextData, DebugLocalWaker, DebugWaker, type Waker } from "./waker.ts";

/** The wakers and the data a context is built with. */
export class ContextBuilder {
	readonly waker: Waker;
	readonly localWaker: Waker;
	readonly ext: ContextData | undefined;

	constructor(waker: Waker, localWaker: Waker, ext: ContextData | undefined) {
		this.waker = waker;
		this.localWaker = localWaker;
		this.ext = ext;
	}
}

/** `Context::local_waker`. */
export function localWaker(context: Context): Waker {
	return context.localWaker;
}

/** `Context::ext`: the data the context was built with, or `unit`, a `()` of the call's own. */
export function ext(context: Context, unit: ContextData): ContextData {
	return context.ext ?? unit;
}

/** `ContextBuilder::from_waker`, whose local waker is the waker. */
export function fromWaker(waker: Waker): ContextBuilder {
	return new ContextBuilder(waker, waker, undefined);
}

/** `ContextBuilder::from`, of what `context` holds. */
export function of(context: Context): ContextBuilder {
	return new ContextBuilder(context.waker, context.localWaker, context.ext);
}

/** `ContextBuilder::waker`. */
export function withWaker(builder: ContextBuilder, waker: Waker): ContextBuilder {
	return new ContextBuilder(waker, builder.localWaker, builder.ext);
}

/** `ContextBuilder::local_waker`. */
export function withLocalWaker(builder: ContextBuilder, waker: Waker): ContextBuilder {
	return new ContextBuilder(builder.waker, waker, builder.ext);
}

/** `ContextBuilder::ext`. */
export function withExt(builder: ContextBuilder, data: ContextData): ContextBuilder {
	return new ContextBuilder(builder.waker, builder.localWaker, data);
}

/** `ContextBuilder::build`. */
export function build(builder: ContextBuilder): Context {
	return new Context(builder.waker, builder.localWaker, builder.ext);
}

/** The derived `Debug` of the builder's private `ExtData`: `Some` of the data, or `None(())`. */
function fmtExt(ext: ContextData | undefined, formatter: Formatter): FmtResult {
	if (ext === undefined) {
		return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "None"), undefined, DebugUnit));
	}
	return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Some"), ext, DebugAnyObject));
}

const DebugUnit: Debug<undefined> = { fmt: (_unit, formatter) => pad(formatter, "()") };

/** `Debug` of `dyn Any`, which writes none of what it holds. */
const DebugAnyObject: Debug<ContextData> = {
	fmt: (_object, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "Any")),
};

const DebugExt: Debug<ContextData | undefined> = { fmt: fmtExt };

/** A `PhantomData` of a type, which writes the type's name. */
function debugMarker(name: string): Debug<undefined> {
	return { fmt: (_marker, formatter) => writeStr(formatter, `PhantomData<${name}>`) };
}

/** Rust's derived `Debug`: each field, and the markers that keep the builder's lifetime invariant. */
export const DebugContextBuilder: Debug<ContextBuilder> = {
	fmt: (builder, formatter) => {
		let made = debugStruct(formatter, "ContextBuilder");
		made = fieldDebugStruct(made, "waker", builder.waker, DebugWaker);
		made = fieldDebugStruct(made, "local_waker", builder.localWaker, DebugLocalWaker);
		made = fieldDebugStruct(made, "ext", builder.ext, DebugExt);
		made = fieldDebugStruct(made, "_marker", undefined, debugMarker("fn(&()) -> &()"));
		made = fieldDebugStruct(made, "_marker2", undefined, debugMarker("*mut ()"));
		return finishDebugStruct(made);
	},
};
