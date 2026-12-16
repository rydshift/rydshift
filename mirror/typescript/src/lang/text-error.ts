// `Box<dyn Error>` made of text: the standard library wraps the text in a private error whose
// `Display` and `Debug` are the text's and which has no source. It crosses a worker's message as
// its text, which this module registers the copy of.
import { registerObject } from "../island/registered.ts";
import { text } from "../island/text-wire.ts";
import { DebugStr, DisplayStr } from "../str/records.ts";
import { COPY_KEY, type ErrorVtable, errorRecord } from "./dyn.ts";
import type { Dyn } from "./dyn.ts";
import type { SortLayout } from "../slice/sort/layout.ts";

/** The key every text error's vtable carries. */
const KEY = "rydshift:text-error";

/** The vtable of an error made of text. */
function vtable(): ErrorVtable {
	const sourceless = (_value: unknown): null => null;
	return {
		...errorRecord(sourceless),
		Error: errorRecord(sourceless),
		Debug: DebugStr,
		Display: DisplayStr,
		[COPY_KEY]: KEY,
	};
}

registerObject(KEY, text, vtable, undefined);

/**
 * The identity a text error keeps: the standard library's error of text is a type no program
 * names, so no identity rustc gives, each 32 hexadecimal digits, is its.
 */
const UNNAMED = "alloc::boxed::convert::StringError";

/** `layout`, the `String`'s, as the error of text keeps it. */
const unnamed = (layout: SortLayout): SortLayout => ({ ...layout, identity: UNNAMED });

/**
 * Registers `layout`, the target's `String`'s, as what a text error a worker's message copies
 * keeps: each module that makes one registers it as it loads, on each side of a message.
 */
export function textErrorLayout(layout: SortLayout): undefined {
	registerObject(KEY, text, vtable, unnamed(layout));
}

/** `Box<dyn Error>` of `value`, which keeps `layout`, the `String`'s the error holds. */
export function textError(value: string, layout: SortLayout): Dyn<ErrorVtable> {
	return { data: value, layout: unnamed(layout), vtable: vtable() };
}
