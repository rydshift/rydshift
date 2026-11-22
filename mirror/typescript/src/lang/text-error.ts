// `Box<dyn Error>` made of text: the standard library wraps the text in a private error whose
// `Display` and `Debug` are the text's and which has no source. It crosses a worker's message as
// its text, which this module registers the copy of.
import { registerObject } from "../island/registered.ts";
import { text } from "../island/wire.ts";
import { DebugStr, DisplayStr } from "../str/records.ts";
import { COPY_KEY, type ErrorVtable } from "./dyn.ts";
import type { Dyn } from "./index.ts";
import type { SortLayout } from "../slice/sort/layout.ts";

/** The key every text error's vtable carries. */
const KEY = "rydshift:text-error";

/** The vtable of an error made of text. */
function vtable(): ErrorVtable {
	const sourceless = (_value: unknown): null => null;
	return {
		source: sourceless,
		Error: { source: sourceless },
		Debug: DebugStr,
		Display: DisplayStr,
		[COPY_KEY]: KEY,
	};
}

registerObject(KEY, text, vtable, undefined);

/**
 * Registers `layout`, the target's `String`'s, as what a text error a worker's message copies
 * keeps: each module that makes one registers it as it loads, on each side of a message.
 */
export function textErrorLayout(layout: SortLayout): undefined {
	registerObject(KEY, text, vtable, layout);
}

/** `Box<dyn Error>` of `value`, which keeps `layout`, the `String`'s the error holds. */
export function textError(value: string, layout: SortLayout): Dyn<ErrorVtable> {
	return { data: value, layout, vtable: vtable() };
}
